pub mod import;
pub mod recherche;

#[derive(Clone, Debug, PartialEq)]
pub struct Verset {
    pub livre: String,
    pub chapitre: i32,
    pub numero: i32,
    pub texte: String,
}
