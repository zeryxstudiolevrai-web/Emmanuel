import json
import re
import sys
from pathlib import Path

from pypdf import PdfReader

BOOKS = [
    "Genese", "Exode", "Levitique", "Nombres", "Deuteronome", "Josue", "Juges",
    "Ruth", "1 Samuel", "2 Samuel", "1 Rois", "2 Rois", "1 Chroniques",
    "2 Chroniques", "Esdras", "Nehemie", "Esther", "Job", "Psaumes",
    "Proverbes", "Ecclesiaste", "Cantique des Cantiques", "Isaie",
    "Jeremie", "Lamentations", "Ezechiel", "Daniel", "Osee", "Joel",
    "Amos", "Abdias", "Jonas", "Michee", "Nahum", "Habaquq", "Sophonie",
    "Aggee", "Zacharie", "Malachie", "Matthieu", "Marc", "Luc", "Jean",
    "Actes", "Romains", "1 Corinthiens", "2 Corinthiens", "Galates",
    "Ephesiens", "Philippiens", "Colossiens", "1 Thessaloniciens",
    "2 Thessaloniciens", "1 Timothee", "2 Timothee", "Tite", "Philemon",
    "Hebreux", "Jacques", "1 Pierre", "2 Pierre", "1 Jean", "2 Jean",
    "3 Jean", "Jude", "Apocalypse",
]


def normalize_book(text):
    cleaned = re.sub(r"[^\w\s]", "", text.upper(), flags=re.UNICODE)
    return cleaned.strip()


def extract_edition(pdf_path: Path, edition: str):
    reader = PdfReader(str(pdf_path))
    verses = []
    current_book = None
    current_chapter = None
    book_index = {}

    for index, book in enumerate(BOOKS, start=1):
        book_index[normalize_book(book)] = index

    for page in reader.pages:
        text = page.extract_text() or ""
        text = text.replace("\r", "\n")

        heading = re.search(r"([A-Z1-3ÉÈÀÊŒ][A-ZÉÈÀÊŒa-z0-9 \-]{2,35})\s+(\d{1,3}):", text)
        if heading:
            possible = normalize_book(heading.group(1))
            if possible in book_index:
                current_book = heading.group(1).title()

        chapter_match = re.search(r"CHAPITRE\s+(\d{1,3})", text, flags=re.IGNORECASE)
        if chapter_match:
            current_chapter = int(chapter_match.group(1))

        if not current_book or current_chapter is None:
            continue

        pattern = re.compile(r"(?:^|\n)\s*(\d{1,3})\s+(.+?)(?=\n\s*\d{1,3}\s+|$)", re.DOTALL)
        for match in pattern.finditer(text):
            number = int(match.group(1))
            verse_text = re.sub(r"\s+", " ", match.group(2)).strip()
            verse_text = re.sub(r"\bCHAPITRE\s+\d+\b", "", verse_text, flags=re.I).strip()
            if verse_text:
                verses.append({
                    "livre": current_book,
                    "chapitre": current_chapter,
                    "numero": number,
                    "texte": verse_text,
                })

    return {
        "edition": edition,
        "livres": [
            {
                "nom": book,
                "testament": "ancien" if index <= 39 else "nouveau",
                "ordre_affichage": index,
            }
            for index, book in enumerate(BOOKS, start=1)
        ],
        "versets": verses,
    }


def main():
    if len(sys.argv) != 4:
        print("Usage: python tools/import_bible.py <edition:catholique|protestante|orthodoxe> <pdf> <sortie.json>")
        raise SystemExit(2)
    edition, pdf, output = sys.argv[1:]
    if edition not in {"catholique", "protestante", "orthodoxe"}:
        raise SystemExit("Edition inconnue")
    result = extract_edition(Path(pdf), edition)
    if not result["versets"]:
        raise SystemExit("Aucun verset reconnu. Le PDF necessite probablement une adaptation du parsing.")
    Path(output).parent.mkdir(parents=True, exist_ok=True)
    Path(output).write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"{len(result['versets'])} versets extraits vers {output}")


if __name__ == "__main__":
    main()
