use crate::basic::lexer_basic::Token::{
    TokenChaine, TokenIdentifiant, TokenMotReserve, TokenNombre, TokenSeparateur,
};
use crate::basic::lexer_basic::TypeMotCle::{
    As, Cls, Color, Defdbl, Defint, Deflng, Defsng, Defstr, Dim, Do, Double, Else, ElseIf, End,
    For, Goto, If, Input, Integer, Locate, Loop, Mid, Next, Step, StringMC, Then, To, Until, Wend,
    While,
};
use crate::basic::lexer_basic::TypeNombre::{Entier, Long, Single};
use crate::basic::lexer_basic::TypeSeparateur::{
    DEUXPOINT, DIFF, DIVE, DIVR, EQU, EXP, FOIS, INF, INFE, MOINS, PARENTF, PARENTO, PLUS,
    POINTVIRGULE, SUP, SUPE, VIRGULE,
};
use crate::basic::lexer_basic::{Token, TypeMotCle, TypeNombre, TypeSeparateur, lexer};

use crate::basic::struct_basic::AstExpression::{
    AstFonction, AstIdentifiant, AstNombreInteger, AstOperateurBinaire,
};
use crate::basic::struct_basic::AstInstruction::{
    AstAffectation, AstAffectationTableau, AstCls, AstDecl, AstDeclVariable, AstEnd, AstGoto,
    AstIf, AstInput, AstInstrLabel, AstMid,
};
use crate::basic::struct_basic::AstLabelEnum::AstLabel;
use crate::basic::struct_basic::AstNomMethode::AstNomFonction;
use crate::basic::struct_basic::AstOperateurBinaireType::{
    Different, DivisionEntiere, DivisionReel, Egal, Exponentiel, Inferieur, InferieurEgal, Moins,
    Multiplication, Plus, Superieur, SuperieurEgal,
};
use crate::basic::struct_basic::{
    AstDeclarationVariable, AstExpression, AstInstruction, AstLabelEnum, AstNomMethode,
    AstOperateurBinaireType, AstOperateurUnaireType, AstProgramme, TypeVariable,
};
use std::cmp::max;
use std::rc::Rc;
use std::slice::Iter;

const DEBUG_PRINT: bool = false;

#[derive(Debug, Clone)]
struct TokenIterator {
    liste_tokens: Vec<Token>,
    index: i32,
}

impl TokenIterator {
    fn new(liste: Vec<Token>) -> TokenIterator {
        TokenIterator {
            liste_tokens: liste.clone(),
            index: -1,
        }
    }

    fn get(&self) -> Option<Token> {
        if self.index + 1 >= 0 && self.index + 1 < self.liste_tokens.len() as i32 {
            Some(self.liste_tokens[(self.index + 1) as usize].clone())
        } else {
            None
        }
    }

    fn get_pos(&self, position: i32) -> Option<Token> {
        if self.index + 1 + position >= 0
            && self.index + 1 + position < self.liste_tokens.len() as i32
        {
            Some(self.liste_tokens[(self.index + 1 + position) as usize].clone())
        } else {
            None
        }
    }

    fn est_identifiant(&self) -> bool {
        if let Some(Token::TokenIdentifiant(_, _)) = self.get() {
            true
        } else {
            false
        }
    }

    fn est_identifiant_pos(&self, position: i32) -> bool {
        if let Some(Token::TokenIdentifiant(_, _)) = self.get_pos(position) {
            true
        } else {
            false
        }
    }

    fn est_mot_cle(&self, mot_cle: TypeMotCle) -> bool {
        if let Some(Token::TokenMotReserve(mot_reserve, _)) = self.get() {
            mot_cle == mot_reserve
        } else {
            false
        }
    }

    fn est_mot_cle_pos(&self, mot_cle: TypeMotCle, position: i32) -> bool {
        if let Some(Token::TokenMotReserve(mot_reserve, _)) = self.get_pos(position) {
            mot_cle == mot_reserve
        } else {
            false
        }
    }

    fn est_mot_cle_fonction(&self) -> bool {
        if let Some(Token::TokenMotReserve(mot_reserve, _)) = self.get() {
            mot_reserve.est_fonction()
        } else {
            false
        }
    }

    fn est_separateur_pos(&self, separateur: TypeSeparateur, position: i32) -> bool {
        if let Some(Token::TokenSeparateur(x, _)) = self.get_pos(position) {
            x == separateur
        } else {
            false
        }
    }

    fn est_separateur(&self, separateur: TypeSeparateur) -> bool {
        if let Some(Token::TokenSeparateur(x, _)) = self.get() {
            x == separateur
        } else {
            false
        }
    }

    fn est_nombre(&self) -> bool {
        if let Some(TokenNombre(_, _, _, _, _, _)) = self.get() {
            true
        } else {
            false
        }
    }

    fn est_nombre_pos(&self, position: i32) -> bool {
        if let Some(TokenNombre(_, _, _, _, _, _)) = self.get_pos(position) {
            true
        } else {
            false
        }
    }

    fn est_chaine(&self) -> bool {
        if let Some(Token::TokenChaine(_, _)) = self.get() {
            true
        } else {
            false
        }
    }

    fn est_chaine_pos(&self, position: i32) -> bool {
        if let Some(Token::TokenChaine(_, _)) = self.get_pos(position) {
            true
        } else {
            false
        }
    }

    fn est_label(&self) -> bool {
        if let Some(Token::TokenIdentifiant(_, _)) = self.get() {
            let mut i = 1;
            while self.est_identifiant_pos(i) {
                i += 1;
            }
            self.est_separateur_pos(DEUXPOINT, i)
        } else {
            false
        }
    }

    fn len(&self) -> usize {
        if self.index < 0 {
            self.liste_tokens.len()
        } else {
            max(self.liste_tokens.len() - (self.index + 1) as usize, 0)
        }
    }

    fn est_affectation_tableau(&self) -> bool {
        if let Some(Token::TokenSeparateur(PARENTO, _)) = self.get_pos(1) {
            let mut i = 1;
            while !self.est_separateur_pos(PARENTF, i) && (i as usize) < self.len() {
                i += 1;
            }
            if self.est_separateur_pos(PARENTF, i) {
                if self.est_separateur_pos(EQU, i + 1) {
                    true
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        }
    }
}

impl Iterator for TokenIterator {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        if self.index + 1 >= 0 && self.index + 1 < self.liste_tokens.len() as i32 {
            self.index += 1;
            let c = self.liste_tokens.get(self.index as usize).unwrap();
            Some(c.clone())
        } else {
            self.index = self.liste_tokens.len() as i32;
            None
        }
    }
}

#[derive(Debug)]
struct Compteur {
    compteur_if: i32,
}

impl Compteur {
    fn new() -> Compteur {
        Compteur { compteur_if: 1 }
    }

    fn next_if(&mut self) -> i32 {
        let no = self.compteur_if;
        self.compteur_if += 1;
        no
    }
}

pub fn parse_basic(contenu_fichier: String) -> std::io::Result<AstProgramme> {
    let liste_tokens: Result<Vec<Vec<Token>>, String> = lexer(contenu_fichier);

    if DEBUG_PRINT {
        println!("liste token : {:?}", liste_tokens);
    }

    match liste_tokens {
        Ok(liste_token_ok) => {
            let res = parsing_programme(liste_token_ok);
            match res {
                Ok(programme) => Ok(programme),
                Err(err) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, err)),
            }
        }
        Err(err) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, err)),
    }
}

fn parsing_programme(liste_tokens: Vec<Vec<Token>>) -> Result<AstProgramme, String> {
    let mut programme = AstProgramme {
        liste_instructions: Vec::new(),
    };

    let mut compteur = Compteur::new();

    let mut iter = liste_tokens.iter();

    while let Some(ligne) = iter.next() {
        if ligne.len() == 0 {
            continue;
        }

        let mut token_iterator = TokenIterator::new(ligne.clone());

        let label = parse_label(&mut token_iterator)?;

        // les instructions
        let mut liste_instructions =
            parse_instruction(&mut token_iterator, label, &mut iter, &mut compteur)?;
        if !liste_instructions.is_empty() {
            programme.liste_instructions.append(&mut liste_instructions);
        }
    }

    Ok(programme)
}

fn parsing_liste_instruction(
    mut liste_instructions_iter: &mut Iter<Vec<Token>>,
    compteur: &mut Compteur,
    mot_cle: TypeMotCle,
) -> Result<(Vec<AstInstruction>, Option<TypeMotCle>), String> {
    let mut liste_instruction_actif: Vec<AstInstruction> = vec![];
    let mut mot_cle_retourne = None;
    let mut nb_parcourt = 0;

    dbg!(
        "debut parsing_liste_instruction",
        //liste_instructions_iter.clone(),
        debug_iter(liste_instructions_iter.clone())
    );

    while let Some(ligne) = liste_instructions_iter.next() {
        let mut token_iterator2 = TokenIterator::new(ligne.clone());

        nb_parcourt += 1;

        dbg!("token:", token_iterator2.clone());

        if token_iterator2.est_mot_cle(mot_cle.clone()) {
            mot_cle_retourne = Some(mot_cle.clone());

            dbg!("mot_cle:", mot_cle.clone());

            break;
        } else {
            // les intructions
            let v: Vec<Vec<Token>> = vec![];
            //let mut iter = v.iter();
            // let &mut iter = liste_instructions_iter;

            dbg!("avant instruction:", liste_instructions_iter.clone());

            let mut liste_instructions2 = parse_instruction(
                &mut token_iterator2,
                None,
                &mut liste_instructions_iter,
                compteur,
            )?;
            liste_instruction_actif.append(&mut liste_instructions2);

            dbg!("apres instruction:", liste_instructions_iter.clone());
        }
    }

    dbg!("fin nb_parcourt", nb_parcourt);

    dbg!(
        "fin parsing_liste_instruction",
        // liste_instructions_iter.clone(),
        debug_iter(liste_instructions_iter.clone())
    );

    Ok((liste_instruction_actif, mot_cle_retourne))
}

fn debug_iter(iter: Iter<Vec<Token>>) -> String {
    let iter2 = iter
        .clone()
        .map(|v| v.iter().map(|t| debug_token(t)).collect::<Vec<String>>())
        .collect::<Vec<Vec<String>>>();
    format!("{:?}", iter2)
}

fn debug_token(token: &Token) -> String {
    match token {
        TokenNombre(n16, n32, f32, f64, type_nombre, _) => format!(
            "TokenNombre({}, {}, {}, {}, {:?})",
            n16, n32, f32, f64, type_nombre
        ),
        TokenIdentifiant(mot_cle, ..) => format!("TokenIdentifiant({})", mot_cle),
        TokenSeparateur(type_separateur, ..) => format!("TokenSeparateur({:?})", type_separateur),
        TokenMotReserve(mot_cle, ..) => format!("TokenMotReserve({:?})", mot_cle),
        TokenChaine(s, _) => format!("TokenChaine({})", s),
    }
}

fn parse_label(token_iterator: &mut TokenIterator) -> Result<Option<AstLabelEnum>, String> {
    let mut label: Option<AstLabelEnum> = None;

    // le label
    if token_iterator.est_nombre() {
        let nombre = token_iterator.next().unwrap();
        match nombre.clone() {
            TokenNombre(n16, n32, _, _, type_nombre, _) => {
                label = {
                    match type_nombre {
                        Entier => Some(AstLabel(n16.to_string())),
                        Long => Some(AstLabel(n32.to_string())),
                        _ => {
                            return Err(format!("token {:?} n'est pas un nombre entier", nombre));
                        }
                    }
                }
            }
            _ => {
                return Err(format!("token {:?} n'est pas un nombre", nombre));
            }
        }
    } else if token_iterator.est_label() {
        let label_ident = token_iterator.next().unwrap();
        if let Token::TokenIdentifiant(ident, _) = label_ident {
            label = Some(AstLabel(ident));
            let deux_point = token_iterator.next().unwrap();
            if let Token::TokenSeparateur(DEUXPOINT, _) = deux_point {
            } else {
                return Err(format!("token {:?} n'est pas un deux point", deux_point));
            }
        } else {
            return Err(format!("token {:?} n'est pas un label", label_ident));
        }
    }

    Ok(label)
}

fn parse_instruction(
    mut token_iterator: &mut TokenIterator,
    label: Option<AstLabelEnum>,
    liste_instructions_iter: &mut Iter<Vec<Token>>,
    compteur: &mut Compteur,
) -> Result<Vec<AstInstruction>, String> {
    let mut debut_instr = vec![];

    dbg!(token_iterator.len());
    dbg!(token_iterator.get());

    if label.is_some() {
        let instruction = AstInstrLabel(label.unwrap());
        debut_instr.push(instruction);
    }
    if token_iterator.len() == 0 {
        return Ok(debut_instr);
    }
    if token_iterator.est_identifiant()
        && (token_iterator.est_separateur_pos(EQU, 1) || token_iterator.est_affectation_tableau())
    {
        // affectation
        let affectation_tab = token_iterator.est_affectation_tableau();
        let instr = affectation(&mut token_iterator, affectation_tab)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_identifiant() {
        // appel de méthode
        let instr = parse_appel_methode(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(TypeMotCle::Print) {
        let instr = parse_print(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Goto) {
        let instr = parse_goto(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(If) {
        let mut instrs = parse_if(&mut token_iterator, liste_instructions_iter, compteur)?;
        debut_instr.append(&mut instrs);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Input) {
        let instr = parse_input(&mut token_iterator);
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(End) {
        let instr = parse_end(&mut token_iterator);
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(While) {
        let mut liste_instr = parse_while(&mut token_iterator, compteur, liste_instructions_iter)?;
        debut_instr.append(&mut liste_instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Do) {
        let mut liste_instr =
            parse_do_while(&mut token_iterator, compteur, liste_instructions_iter)?;
        debut_instr.append(&mut liste_instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(For) {
        dbg!("for instr");
        let mut liste_instr = parse_for(&mut token_iterator, compteur, liste_instructions_iter)?;
        debut_instr.append(&mut liste_instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Cls) {
        // ne fait rien
        let instr = parse_cls(&mut token_iterator);
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Defint)
        || token_iterator.est_mot_cle(Deflng)
        || token_iterator.est_mot_cle(Defsng)
        || token_iterator.est_mot_cle(Defdbl)
        || token_iterator.est_mot_cle(Defstr)
    {
        let instr = parse_declaration_defaut(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Dim) {
        let instr = parse_declaration(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Mid) {
        let instr = parse_mid(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Locate) {
        let instr = parse_locate(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else if token_iterator.est_mot_cle(Color) {
        let instr = parse_color(&mut token_iterator)?;
        debut_instr.push(instr);
        Ok(debut_instr)
    } else {
        Err(format!("instruction inconnue {:?}", token_iterator.get()))
    }
}

fn parse_color(token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    token_iterator.next();

    let mut liste_expression = vec![];

    loop {
        let exp1 = parsing_expression(token_iterator);
        liste_expression.push(exp1.0);

        if token_iterator.est_separateur(VIRGULE) {
            token_iterator.next();
        } else {
            break;
        }
    }
    if liste_expression.len() < 1 || liste_expression.len() > 3 {
        return Err("le nombre de paramètres doit être entre 1 et 3".to_string());
    }

    Ok(AstInstruction::AstColor(
        liste_expression.get(0).cloned(),
        liste_expression.get(1).cloned(),
        liste_expression.get(2).cloned(),
    ))
}

fn parse_locate(token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    token_iterator.next();

    let mut liste_expression = vec![];

    loop {
        let exp1 = parsing_expression(token_iterator);
        liste_expression.push(exp1.0);

        if token_iterator.est_separateur(VIRGULE) {
            token_iterator.next();
        } else {
            break;
        }
    }

    Ok(AstInstruction::AstLocate(
        liste_expression.get(0).cloned(),
        liste_expression.get(1).cloned(),
        liste_expression.get(2).cloned(),
        liste_expression.get(3).cloned(),
        liste_expression.get(4).cloned(),
    ))
}

fn parse_mid(token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    token_iterator.next();

    let variable;

    let mut liste_expression = vec![];

    if token_iterator.est_separateur(PARENTO) {
        token_iterator.next();

        if token_iterator.est_identifiant() {
            if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
                variable = ident;
            } else {
                return Err(format!(
                    "token {:?} n'est pas un identifiant",
                    token_iterator.get()
                ));
            }
        } else {
            return Err(format!(
                "token {:?} n'est pas un identifiant",
                token_iterator.get()
            ));
        }

        if token_iterator.est_separateur(VIRGULE) {
            token_iterator.next();
        } else {
            return Err(format!(
                "token {:?} n'est pas une virgule",
                token_iterator.get()
            ));
        }

        loop {
            let exp1 = parsing_expression(token_iterator);
            liste_expression.push(exp1.0);

            if token_iterator.est_separateur(VIRGULE) {
                token_iterator.next();
            } else {
                break;
            }
        }

        if token_iterator.est_separateur(PARENTF) {
            token_iterator.next();
        } else {
            return Err(format!(
                "token {:?} n'est pas une parenthèse ouvrante",
                token_iterator.get()
            ));
        }
    } else {
        return Err(format!(
            "token {:?} n'est pas une parenthèse fermante",
            token_iterator.get()
        ));
    }

    if token_iterator.est_separateur(EQU) {
        token_iterator.next();
    } else {
        return Err(format!(
            "token {:?} n'est pas un séparateur d'égalité",
            token_iterator.get()
        ));
    }

    let exp_valeur = parsing_expression(token_iterator);
    let exp_valeur2 = exp_valeur.0;

    if liste_expression.len() != 1 && liste_expression.len() != 2 {
        return Err(format!(
            "L'instruction mid$  ne peut avoir que 2 ou 3 paramètres {:?}",
            token_iterator.get()
        ));
    }

    let exp_indice = liste_expression.get(0).unwrap();

    let exp_len_opt;

    if liste_expression.len() == 1 {
        exp_len_opt = None;
    } else {
        exp_len_opt = Some(liste_expression.get(1).unwrap().clone());
    }

    let instr = AstMid(variable, exp_indice.clone(), exp_len_opt, exp_valeur2);

    Ok(instr)
}

fn parse_cls(token_iterator: &mut &mut TokenIterator) -> AstInstruction {
    token_iterator.next();
    AstCls()
}

fn parse_declaration(token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    if let Some(Token::TokenMotReserve(Dim, _)) = token_iterator.next() {
        // DIM
    } else {
        return Err(format!(
            "token {:?} n'est pas un mot clé Dim",
            token_iterator.get()
        ));
    }

    let mut liste_instr = vec![];

    let variable;

    if token_iterator.est_identifiant() {
        if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
            variable = ident;
        } else {
            return Err(format!(
                "token {:?} n'est pas un identifiant",
                token_iterator.get()
            ));
        }
    } else {
        return Err(format!(
            "token {:?} n'est pas un identifiant",
            token_iterator.get()
        ));
    }

    let mut liste_expression = vec![];

    if token_iterator.est_separateur(PARENTO) {
        token_iterator.next();

        loop {
            let exp1 = parsing_expression(token_iterator);
            liste_expression.push(exp1.0);

            if token_iterator.est_separateur(VIRGULE) {
                token_iterator.next();
            } else {
                break;
            }
        }

        if token_iterator.est_separateur(PARENTF) {
            token_iterator.next();
        } else {
            return Err(format!(
                "token {:?} n'est pas une parenthèse fermante",
                token_iterator.get()
            ));
        }
    }

    let mut type_variable: Option<TypeVariable> = None;

    if token_iterator.est_mot_cle(As) {
        token_iterator.next();

        if token_iterator.est_mot_cle(Integer)
            || token_iterator.est_mot_cle(TypeMotCle::Long)
            || token_iterator.est_mot_cle(TypeMotCle::Single)
            || token_iterator.est_mot_cle(Double)
            || token_iterator.est_mot_cle(StringMC)
        {
            if let Token::TokenMotReserve(ident, _) = token_iterator.next().unwrap() {
                type_variable = Some(match ident {
                    Integer => TypeVariable::Integer,
                    TypeMotCle::Long => TypeVariable::Long,
                    TypeMotCle::Single => TypeVariable::Single,
                    Double => TypeVariable::Double,
                    StringMC => TypeVariable::String,
                    _ => {
                        return Err(format!(
                            "token {:?} n'est pas un identifiant",
                            token_iterator.get()
                        ));
                    }
                })
            } else {
                return Err(format!(
                    "token {:?} n'est pas un identifiant",
                    token_iterator.get()
                ));
            }
        } else {
            return Err(format!(
                "token {:?} n'est pas un identifiant",
                token_iterator.get()
            ));
        }
    }

    liste_instr.push(AstDeclarationVariable {
        nom_variable: variable,
        type_variable,
        liste_dimensions: liste_expression,
    });

    if token_iterator.est_separateur(VIRGULE) {
        token_iterator.next();
    }

    Ok(AstDeclVariable(liste_instr))
}

fn parse_declaration_defaut(
    token_iterator: &mut &mut TokenIterator,
) -> Result<AstInstruction, String> {
    let type_variables;

    if let Some(Token::TokenMotReserve(mot_reserve, _)) = token_iterator.next() {
        if mot_reserve == Defint {
            type_variables = TypeVariable::Integer;
        } else if mot_reserve == Deflng {
            type_variables = TypeVariable::Long;
        } else if mot_reserve == Defsng {
            type_variables = TypeVariable::Single;
        } else if mot_reserve == Defdbl {
            type_variables = TypeVariable::Double;
        } else if mot_reserve == Defstr {
            type_variables = TypeVariable::String;
        } else {
            return Err(format!(
                "token {:?} n'est pas un mot clé de déclaration",
                token_iterator.get()
            ));
        }
    } else {
        return Err(format!(
            "token {:?} n'est pas un mot clé de déclaration",
            token_iterator.get()
        ));
    }

    let mut liste_variables = Vec::new();

    loop {
        let variable;

        if token_iterator.est_identifiant() {
            if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
                variable = ident;
            } else {
                return Err(format!(
                    "token {:?} n'est pas un identifiant",
                    token_iterator.get()
                ));
            }
        } else {
            return Err(format!(
                "token {:?} n'est pas un identifiant",
                token_iterator.get()
            ));
        }

        if token_iterator.est_separateur(MOINS) {
            token_iterator.next();
            let variable2;
            if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
                variable2 = ident;
                let tmp = vec![variable, variable2];
                liste_variables.push(tmp);
            } else {
                return Err(format!(
                    "token {:?} n'est pas un identifiant",
                    token_iterator.get()
                ));
            }
        } else {
            let tmp = vec![variable];
            liste_variables.push(tmp);
        }
        if token_iterator.est_separateur(VIRGULE) {
            token_iterator.next();
        } else {
            break;
        }
    }

    Ok(AstDecl(type_variables, liste_variables))
}

fn parse_for(
    mut token_iterator: &mut TokenIterator,
    compteur: &mut Compteur,
    liste_instructions_iter: &mut Iter<Vec<Token>>,
) -> Result<Vec<AstInstruction>, String> {
    let mut debut_instr: Vec<AstInstruction> = vec![];
    let debut = token_iterator.next();

    let variable;

    if token_iterator.est_identifiant() {
        if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
            variable = ident;
        } else {
            return Err(format!(
                "token {:?} n'est pas un identifiant",
                token_iterator.get()
            ));
        }
    } else {
        return Err(format!(
            "token {:?} n'est pas un identifiant",
            token_iterator.get()
        ));
    }

    if token_iterator.est_separateur(EQU) {
        token_iterator.next();
    } else {
        return Err(format!(
            "token {:?} n'est pas un séparateur",
            token_iterator.get()
        ));
    }

    let exp1 = parsing_expression(&mut token_iterator);

    if token_iterator.est_mot_cle(To) {
        token_iterator.next();
    } else {
        return Err(format!("token {:?} n'est pas to", token_iterator.get()));
    }

    let exp2 = parsing_expression(&mut token_iterator);

    let mut exp3 = AstNombreInteger(1);
    if token_iterator.est_mot_cle(Step) {
        token_iterator.next();

        let exp03 = parsing_expression(&mut token_iterator);
        exp3 = exp03.0;
    }

    // let mut liste_instruction_actif: Vec<AstInstruction> = vec![];
    //
    // while let Some(ligne) = liste_instructions_iter.next() {
    //     let mut token_iterator2 = TokenIterator::new(ligne.clone());
    //
    //     if token_iterator2.est_mot_cle(Next) {
    //         token_iterator2.next();
    //
    //         break;
    //     } else {
    //         // les intructions
    //         let v: Vec<Vec<Token>> = vec![];
    //         let mut iter = v.iter();
    //
    //         let mut liste_instructions2 =
    //             parse_instruction(&mut token_iterator2, None, &mut iter, compteur)?;
    //         liste_instruction_actif.append(&mut liste_instructions2);
    //     }
    // }

    dbg!(
        "liste iter avant parsing instruction",
        liste_instructions_iter.clone(),
        debut.clone()
    );

    let tmp = parsing_liste_instruction(liste_instructions_iter, compteur, Next)?;

    dbg!(
        "liste iter apres parsing instruction",
        liste_instructions_iter.clone(),
        tmp.clone(),
        debut.clone()
    );

    let mut liste_instruction_actif = tmp.0;

    if let Some(mot_cle_retourne) = tmp.1
        && mot_cle_retourne == Next
    {
        //liste_instructions_iter.next();
    } else {
        dbg!(
            "erreur next",
            liste_instruction_actif.clone(),
            liste_instructions_iter.clone(),
            token_iterator.clone()
        );
        return Err(format!("token {:?} n'est pas next", token_iterator.get()));
    }

    dbg!("actif:", liste_instruction_actif.clone());

    let no = compteur.next_if();
    let label_debut = AstLabel(format!("_for_debut{}", no).to_string());
    let label_suite = AstLabel(format!("_for_suite{}", no).to_string());
    let label_fin = AstLabel(format!("_for_fin{}", no).to_string());
    let label_inf = AstLabel(format!("_for_inf{}", no).to_string());
    let step = format!("_step{}", no);

    let exp_fin_sup = AstOperateurBinaire(
        Superieur,
        Rc::new(AstIdentifiant(variable.clone())),
        Rc::new(exp2.0.clone()),
    );

    let exp_fin_inf = AstOperateurBinaire(
        Inferieur,
        Rc::new(AstIdentifiant(variable.clone())),
        Rc::new(exp2.0),
    );

    let incr = AstOperateurBinaire(
        Plus,
        Rc::new(AstIdentifiant(variable.clone())),
        Rc::new(AstIdentifiant(step.clone())),
    );

    let exp_test_step = AstOperateurBinaire(
        Inferieur,
        Rc::new(AstIdentifiant(step.clone())),
        Rc::new(AstNombreInteger(0)),
    );

    debut_instr.push(AstAffectation(variable.clone(), exp1.0));
    debut_instr.push(AstAffectation(step.clone(), exp3.clone()));

    debut_instr.push(AstInstrLabel(label_debut.clone()));

    debut_instr.push(AstIf(exp_test_step, label_inf.clone()));

    // test si variable > max
    debut_instr.push(AstIf(exp_fin_sup, label_fin.clone()));

    debut_instr.push(AstGoto(label_suite.clone()));

    // test si variable < min
    debut_instr.push(AstInstrLabel(label_inf));

    debut_instr.push(AstIf(exp_fin_inf, label_fin.clone()));

    // la boucle d'instruction
    debut_instr.push(AstInstrLabel(label_suite));

    debut_instr.append(&mut liste_instruction_actif);

    debut_instr.push(AstAffectation(variable.clone(), incr));

    debut_instr.push(AstGoto(label_debut));

    debut_instr.push(AstInstrLabel(label_fin));

    Ok(debut_instr)
}

fn parse_do_while(
    mut token_iterator: &mut TokenIterator,
    compteur: &mut Compteur,
    liste_instructions_iter: &mut Iter<Vec<Token>>,
) -> Result<Vec<AstInstruction>, String> {
    let mut debut_instr: Vec<AstInstruction> = vec![];
    token_iterator.next();

    let mut debut_while = false;
    let mut debut_until = false;
    let mut fin_while = false;
    let mut fin_until = false;
    let mut exp_debut: Option<AstExpression> = None;
    let mut exp_fin: Option<AstExpression> = None;

    if token_iterator.est_mot_cle(While) {
        token_iterator.next();
        debut_while = true;
    } else if token_iterator.est_mot_cle(Until) {
        token_iterator.next();
        debut_until = true;
    }

    if debut_while || debut_until {
        let exp = parsing_expression(&mut token_iterator);
        exp_debut = Some(exp.0);
    }

    let mut liste_instruction_actif: Vec<AstInstruction> = vec![];

    while let Some(ligne) = liste_instructions_iter.next() {
        let mut token_iterator2 = TokenIterator::new(ligne.clone());

        if token_iterator2.est_mot_cle(Loop) {
            token_iterator2.next();

            if token_iterator2.est_mot_cle(While) {
                token_iterator2.next();
                fin_while = true;
            } else if token_iterator2.est_mot_cle(Until) {
                token_iterator2.next();
                fin_until = true;
            }

            if fin_while || fin_until {
                let exp = parsing_expression(&mut token_iterator2);
                exp_fin = Some(exp.0);
            }

            break;
        } else {
            // les intructions
            let v: Vec<Vec<Token>> = vec![];
            let mut iter = v.iter();

            let mut liste_instructions2 =
                parse_instruction(&mut token_iterator2, None, &mut iter, compteur)?;
            liste_instruction_actif.append(&mut liste_instructions2);
        }
    }

    if (debut_while || debut_until) && (fin_while || fin_until) {
        return Err("while ou until au début et à la fin".to_string());
    }

    let no = compteur.next_if();
    let label_debut = AstLabel(format!("_do_while_debut{}", no).to_string());
    let label_suite = AstLabel(format!("_do_while_suite{}", no).to_string());
    let label_fin = AstLabel(format!("_do_while_fin{}", no).to_string());

    if fin_while || fin_until {
        debut_instr.push(AstGoto(label_suite.clone()));
    }

    debut_instr.push(AstInstrLabel(label_debut.clone()));

    if debut_while || fin_while {
        if debut_while {
            debut_instr.push(AstIf(exp_debut.unwrap(), label_suite.clone()));
        } else {
            debut_instr.push(AstIf(exp_fin.unwrap(), label_suite.clone()));
        }
        debut_instr.push(AstGoto(label_fin.clone()));
    } else if debut_until || fin_until {
        if debut_until {
            debut_instr.push(AstIf(exp_debut.unwrap(), label_fin.clone()));
        } else {
            debut_instr.push(AstIf(exp_fin.unwrap(), label_fin.clone()));
        }
        debut_instr.push(AstGoto(label_suite.clone()));
    }

    debut_instr.push(AstInstrLabel(label_suite));

    debut_instr.append(&mut liste_instruction_actif);

    debut_instr.push(AstGoto(label_debut));

    debut_instr.push(AstInstrLabel(label_fin));
    Ok(debut_instr)
}

fn parse_while(
    mut token_iterator: &mut TokenIterator,
    compteur: &mut Compteur,
    liste_instructions_iter: &mut Iter<Vec<Token>>,
) -> Result<Vec<AstInstruction>, String> {
    let mut debut_instr: Vec<AstInstruction> = vec![];
    token_iterator.next();
    let exp = parsing_expression(&mut token_iterator);

    let no = compteur.next_if();
    let label_debut = AstLabel(format!("_while_debut{}", no).to_string());
    let label_suite = AstLabel(format!("_while_suite{}", no).to_string());
    let label_fin = AstLabel(format!("_while_fin{}", no).to_string());

    let mut liste_instruction_actif: Vec<AstInstruction> = vec![];

    while let Some(ligne) = liste_instructions_iter.next() {
        let mut token_iterator2 = TokenIterator::new(ligne.clone());

        if token_iterator2.est_mot_cle(Wend) {
            break;
        } else {
            // les intructions
            let v: Vec<Vec<Token>> = vec![];
            let mut iter = v.iter();

            let mut liste_instructions2 =
                parse_instruction(&mut token_iterator2, None, &mut iter, compteur)?;
            liste_instruction_actif.append(&mut liste_instructions2);
        }
    }

    let instruction = AstInstrLabel(label_debut.clone());
    debut_instr.push(instruction);
    let instruction = AstIf(exp.0, label_suite.clone());
    debut_instr.push(instruction);
    let instruction = AstGoto(label_fin.clone());
    debut_instr.push(instruction);
    let instruction = AstInstrLabel(label_suite);
    debut_instr.push(instruction);
    debut_instr.append(&mut liste_instruction_actif);
    let instruction = AstGoto(label_debut);
    debut_instr.push(instruction);
    let instruction = AstInstrLabel(label_fin);
    debut_instr.push(instruction);
    Ok(debut_instr)
}

fn parse_end(token_iterator: &mut &mut TokenIterator) -> AstInstruction {
    token_iterator.next();
    AstEnd()
}
fn parse_goto(token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    token_iterator.next();
    let identifiant = token_iterator.next().unwrap();
    if let Token::TokenIdentifiant(s, _) = identifiant {
        let instruction = AstGoto(AstLabel(s.to_string()));
        Ok(instruction)
    } else {
        Err(format!("token {:?} n'est pas un identifiant", identifiant))
    }
}

fn parse_print(mut token_iterator: &mut &mut TokenIterator) -> Result<AstInstruction, String> {
    if let Token::TokenMotReserve(_, _) = token_iterator.next().unwrap() {
        let mut liste_expressions: Vec<AstExpression> = vec![];
        let mut separateur_virgule_liste: Vec<bool> = vec![];
        loop {
            if token_iterator.len() == 0 {
                break;
            }
            let exp = parsing_expression(&mut token_iterator);
            if DEBUG_PRINT {
                let tmp = exp.0.clone();
                println!("parsing appel print exp: {:?}", tmp);
            }
            liste_expressions.push(exp.0);
            if token_iterator.len() > 0 && separateur_parametre_print(token_iterator.get().unwrap())
            {
                let separateur_virgule: bool;
                if let Some(Token::TokenSeparateur(s, _)) = token_iterator.next() {
                    separateur_virgule = s == VIRGULE;
                } else {
                    panic!(
                        "token {:?} n'est pas un séparateur",
                        token_iterator.get().unwrap()
                    );
                };
                separateur_virgule_liste.push(separateur_virgule);
            } else {
                break;
            }
        }

        let instruction = AstInstruction::AstAppelMethode(
            "print".to_string(),
            liste_expressions,
            separateur_virgule_liste,
        );

        Ok(instruction)
    } else {
        Err(format!(
            "token {:?} n'est pas un identifiant",
            token_iterator.get()
        ))
    }
}

fn parse_appel_methode(
    mut token_iterator: &mut &mut TokenIterator,
) -> Result<AstInstruction, String> {
    if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
        if DEBUG_PRINT {
            println!("appel {}", ident);
        }
        let mut liste_expressions: Vec<AstExpression> = vec![];
        let mut separateur_virgule_liste: Vec<bool> = vec![];
        loop {
            let exp = parsing_expression(&mut token_iterator);
            let tmp = exp.0.clone();
            if DEBUG_PRINT {
                println!("parsing appel exp: {:?}", tmp);
            }
            liste_expressions.push(exp.0);
            if token_iterator.len() > 0
                && separateur_parametre(&ident, token_iterator.get().unwrap())
            {
                let separateur_virgule: bool;
                if let Some(Token::TokenSeparateur(s, _)) = token_iterator.next() {
                    separateur_virgule = s == VIRGULE;
                } else {
                    return Err(format!(
                        "token {:?} n'est pas un séparateur",
                        token_iterator.get().unwrap()
                    ));
                };
                separateur_virgule_liste.push(separateur_virgule);
            } else {
                break;
            }
        }

        let instruction =
            AstInstruction::AstAppelMethode(ident, liste_expressions, separateur_virgule_liste);

        Ok(instruction)
    } else {
        Err(format!(
            "token {:?} n'est pas un identifiant",
            token_iterator.get()
        ))
    }
}

fn affectation(
    mut token_iterator: &mut &mut TokenIterator,
    affectation_tableau: bool,
) -> Result<AstInstruction, String> {
    if let Token::TokenIdentifiant(ident, _) = token_iterator.next().unwrap() {
        if DEBUG_PRINT {
            println!("affectation {}", ident);
        }
        if affectation_tableau {
            if token_iterator.est_separateur(PARENTO) {
                token_iterator.next();
            } else {
                panic!("il manque le séparateur '(': {:?}", token_iterator.get())
            }
            let exp = parsing_expression(&mut token_iterator);
            if token_iterator.est_separateur(PARENTF) {
                token_iterator.next();
            } else {
                panic!("il manque le séparateur ')'")
            }
            if token_iterator.est_separateur(EQU) {
                token_iterator.next();
            } else {
                panic!("il manque le séparateur '='")
            }
            let exp2 = parsing_expression(&mut token_iterator);
            let instruction = AstAffectationTableau(ident.clone(), vec![exp.0], exp2.0);
            Ok(instruction)
        } else {
            token_iterator.next();

            let exp = parsing_expression(&mut token_iterator);
            let instruction = AstAffectation(ident.clone(), exp.0);
            Ok(instruction)
        }
    } else {
        Err(format!(
            "token {:?} n'est pas un identifiant",
            token_iterator.get()
        ))
    }
}

fn parse_if(
    mut token_iterator: &mut &mut TokenIterator,
    liste_instructions_iter: &mut Iter<Vec<Token>>,
    compteur: &mut Compteur,
) -> Result<Vec<AstInstruction>, String> {
    let mut debut_instr: Vec<AstInstruction> = vec![];
    token_iterator.next();
    let exp = parsing_expression(&mut token_iterator);
    if token_iterator.est_mot_cle(Then) {
        token_iterator.next();
    } else {
        return Err(format!(
            "token {:?} n'est pas un mot clé Then",
            token_iterator.get()
        ));
    }
    if token_iterator.len() == 0 {
        let no = compteur.next_if();
        let label_if = AstLabel(format!("_if_then{}", no).to_string());
        let label_end = AstLabel(format!("_if_end{}", no).to_string());
        let label_else = AstLabel(format!("_if_else{}", no).to_string());
        let label_else_if_debut = AstLabel(format!("_if_else_if_debut{}", no).to_string());
        let mut label_else_if_debut2 = label_else_if_debut.clone();
        let mut liste_label_else_if: Vec<AstLabelEnum> = vec![];
        let mut liste_instruction = vec![];
        let mut compteur_label_else_if = 1;

        let mut liste_instruction_if: Vec<AstInstruction> = vec![];
        let mut liste_instruction_else: Vec<AstInstruction> = vec![];
        let mut liste_instruction_else_if: Vec<Vec<AstInstruction>> = vec![];
        let mut liste_instruction_actif: &mut Vec<AstInstruction> = &mut liste_instruction_if;
        while let Some(ligne) = liste_instructions_iter.next() {
            let mut token_iterator2 = TokenIterator::new(ligne.clone());

            if token_iterator2.est_mot_cle(End) && token_iterator2.est_mot_cle_pos(If, 1) {
                // end if
                break;
            } else if token_iterator2.est_mot_cle(ElseIf) {
                // else if
                if !liste_instruction_else.is_empty() {
                    return Err("elseif apres un else".to_string());
                }
                token_iterator2.next();
                liste_instruction_else_if.push(vec![]);
                liste_instruction_actif = liste_instruction_else_if.last_mut().unwrap();
                let n = compteur_label_else_if;
                compteur_label_else_if += 1;
                let exp = parsing_expression(&mut token_iterator2);

                if token_iterator2.est_mot_cle(Then) {
                    token_iterator2.next();
                } else {
                    return Err(format!(
                        "token {:?} n'est pas un mot clé Then",
                        token_iterator2.get()
                    ));
                }

                let label_else_if = AstLabel(format!("_if_else_if{}_{}", no, n).to_string());
                let label_else_if_suite =
                    AstLabel(format!("_if_else_if_suite{}_{}", no, n).to_string());
                liste_instruction_actif.push(AstInstrLabel(label_else_if_debut2.clone()));
                liste_instruction_actif.push(AstIf(exp.0, label_else_if.clone()));
                liste_instruction_actif.push(AstGoto(label_else_if_suite.clone()));
                liste_instruction_actif.push(AstInstrLabel(label_else_if));
                liste_label_else_if.push(label_else_if_suite.clone());
                label_else_if_debut2 = label_else_if_suite;
            } else if token_iterator2.est_mot_cle(Else) {
                // else
                if !liste_instruction_else.is_empty() {
                    return Err("else apres un else".to_string());
                }
                liste_instruction_actif = &mut liste_instruction_else;
            } else {
                // les intructions
                let v: Vec<Vec<Token>> = vec![];
                let mut iter = v.iter();

                let mut liste_instructions2 =
                    parse_instruction(&mut token_iterator2, None, &mut iter, compteur)?;
                liste_instruction_actif.append(&mut liste_instructions2);
            }
        }

        let mut label_suite_if = &label_else;
        if !liste_instruction_else_if.is_empty() {
            label_suite_if = &label_else_if_debut;
        }
        // if
        liste_instruction.push(AstIf(exp.0, label_if.clone()));
        liste_instruction.push(AstGoto(label_suite_if.clone()));
        liste_instruction.push(AstInstrLabel(label_if));
        liste_instruction.append(&mut liste_instruction_if);
        liste_instruction.push(AstGoto(label_end.clone()));

        // else if
        if !liste_instruction_else_if.is_empty() {
            for mut liste_instr in liste_instruction_else_if {
                liste_instruction.append(&mut liste_instr);
                liste_instruction.push(AstGoto(label_end.clone()));
            }

            let label_fin_else_if = liste_label_else_if
                .get(liste_label_else_if.len() - 1)
                .unwrap()
                .clone();
            liste_instruction.push(AstInstrLabel(label_fin_else_if));
        }

        // else
        liste_instruction.push(AstInstrLabel(label_else));
        liste_instruction.append(&mut liste_instruction_else);
        liste_instruction.push(AstInstrLabel(label_end));

        debut_instr.append(&mut liste_instruction);
    } else {
        let no = compteur.next_if();
        let label_if = AstLabel(format!("_if_then{}", no).to_string());
        let label_end = AstLabel(format!("_if_end{}", no).to_string());
        let label_else = AstLabel(format!("_if_else{}", no).to_string());
        let v: Vec<Vec<Token>> = vec![];
        let mut iter = v.iter();
        let mut instruction = parse_instruction(
            &mut token_iterator,
            Some(label_if.clone()),
            &mut iter,
            compteur,
        )?;
        let mut instruction_else: Vec<AstInstruction> = vec![];
        if token_iterator.est_mot_cle(Else) {
            token_iterator.next();

            instruction_else = parse_instruction(&mut token_iterator, None, &mut iter, compteur)?;
        }
        if !instruction.is_empty() || !instruction_else.is_empty() {
            let mut liste_instruction = vec![];
            if instruction_else.is_empty() {
                liste_instruction.push(AstIf(exp.0, label_if));
                liste_instruction.push(AstGoto(label_end.clone()));
                liste_instruction.append(&mut instruction);
                liste_instruction.push(AstInstrLabel(label_end));
            } else {
                liste_instruction.push(AstIf(exp.0, label_if));
                liste_instruction.push(AstGoto(label_else.clone()));
                liste_instruction.append(&mut instruction);
                liste_instruction.push(AstGoto(label_end.clone()));
                liste_instruction.push(AstInstrLabel(label_else));
                liste_instruction.append(&mut instruction_else);
                liste_instruction.push(AstInstrLabel(label_end));
            }
            debut_instr.append(&mut liste_instruction);
        } else {
            return Err("Erreur: pas d'instruction pour le then du if".to_string());
        }
    }
    Ok(debut_instr)
}

fn parse_input(token_iterator: &mut &mut TokenIterator) -> AstInstruction {
    token_iterator.next();
    let retour_ligne: bool;
    if token_iterator.est_separateur(POINTVIRGULE) {
        token_iterator.next();
        retour_ligne = false;
    } else {
        retour_ligne = true;
    }
    let mut prompt: Option<String> = None;
    if token_iterator.est_chaine() {
        if let Token::TokenChaine(chaine, _) = token_iterator.next().unwrap() {
            prompt = Some(chaine.clone());
        }
    }
    let point_interrogation: bool;
    if token_iterator.est_separateur(POINTVIRGULE) {
        token_iterator.next();
        point_interrogation = true;
    } else if token_iterator.est_separateur(VIRGULE) {
        token_iterator.next();
        point_interrogation = false;
    } else {
        point_interrogation = false;
    }
    let mut liste_variables: Vec<String> = Vec::new();
    while token_iterator.est_identifiant() {
        if let Token::TokenIdentifiant(identifiant, _) = token_iterator.next().unwrap() {
            liste_variables.push(identifiant.clone());
        }
        if token_iterator.est_separateur(VIRGULE) {
            token_iterator.next();
        }
    }
    AstInput(prompt, liste_variables, retour_ligne, point_interrogation)
}

fn separateur_parametre(nom_methode: &String, mot: Token) -> bool {
    if nom_methode.to_lowercase() == "print" {
        est_separateur(&mot, VIRGULE) || est_separateur(&mot, POINTVIRGULE)
    } else {
        est_separateur(&mot, VIRGULE)
    }
}

fn separateur_parametre_print(mot: Token) -> bool {
    est_separateur(&mot, VIRGULE) || est_separateur(&mot, POINTVIRGULE)
}

fn est_separateur(token: &Token, separateur_cherche: TypeSeparateur) -> bool {
    match token {
        Token::TokenSeparateur(separateur, _) => separateur == &separateur_cherche,
        _ => false,
    }
}

fn parsing_expression(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    expr_imp(liste_tokens)
}

// expression X IMP Y
fn expr_imp(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_eqv(liste_tokens);

    while liste_tokens.est_mot_cle(TypeMotCle::Imp) {
        liste_tokens.next().unwrap();
        let op2 = expr_eqv(liste_tokens);
        op1 = (
            AstOperateurBinaire(AstOperateurBinaireType::Imp, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}
// expression X EQV Y
fn expr_eqv(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_or(liste_tokens);

    while liste_tokens.est_mot_cle(TypeMotCle::Eqv) {
        liste_tokens.next().unwrap();
        let op2 = expr_or(liste_tokens);
        op1 = (
            AstOperateurBinaire(AstOperateurBinaireType::Eqv, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}
// expression X OR Y ou X XOR Y
fn expr_or(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_and(liste_tokens);

    while liste_tokens.est_mot_cle(TypeMotCle::Or) || liste_tokens.est_mot_cle(TypeMotCle::Xor) {
        let operateur = if liste_tokens.est_mot_cle(TypeMotCle::Or) {
            AstOperateurBinaireType::Or
        } else {
            AstOperateurBinaireType::Xor
        };
        liste_tokens.next().unwrap();
        let op2 = expr_and(liste_tokens);
        op1 = (
            AstOperateurBinaire(operateur, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}

// expression X AND Y
fn expr_and(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_not(liste_tokens);

    while liste_tokens.est_mot_cle(TypeMotCle::And) {
        liste_tokens.next().unwrap();
        let op2 = expr_not(liste_tokens);
        op1 = (
            AstOperateurBinaire(AstOperateurBinaireType::And, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}

// expression NOT X
fn expr_not(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    if liste_tokens.est_mot_cle(TypeMotCle::Not) {
        let mut op1: (AstExpression, u32) = (AstNombreInteger(0), 0);
        while liste_tokens.est_mot_cle(TypeMotCle::Not) {
            liste_tokens.next().unwrap();
            op1 = expr_comparaison(liste_tokens);
            op1 = (
                AstExpression::AstOperateurUnnaire(AstOperateurUnaireType::Not, Rc::new(op1.0)),
                op1.1 + 1,
            )
        }
        op1
    } else {
        expr_comparaison(liste_tokens)
    }
}

// expression X > Y ou X >= Y ou X < Y ou X <= Y ou X = Y ou X <> Y
fn expr_comparaison(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_plus(liste_tokens);

    while liste_tokens.est_separateur_pos(EQU, 0)
        || liste_tokens.est_separateur_pos(SUP, 0)
        || liste_tokens.est_separateur_pos(SUPE, 0)
        || liste_tokens.est_separateur_pos(INF, 0)
        || liste_tokens.est_separateur_pos(INFE, 0)
        || liste_tokens.est_separateur_pos(DIFF, 0)
    {
        let token1 = liste_tokens.next().unwrap();
        let op2 = expr_plus(liste_tokens);
        if let Token::TokenSeparateur(separateur, _) = token1 {
            op1 = (
                AstOperateurBinaire(
                    calcul_type_operation_binaire(separateur),
                    Rc::new(op1.0),
                    Rc::new(op2.0),
                ),
                op1.1 + op2.1 + 1,
            )
        } else {
            panic!("Expected separator after expression")
        }
    }
    op1
}

// expression X + Y ou X - Y
fn expr_plus(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_mod(liste_tokens);

    while liste_tokens.est_separateur_pos(PLUS, 0) || liste_tokens.est_separateur_pos(MOINS, 0) {
        let token1 = liste_tokens.next().unwrap();
        let op2 = expr_mod(liste_tokens);
        if let Token::TokenSeparateur(separateur, _) = token1 {
            op1 = (
                AstOperateurBinaire(
                    calcul_type_operation_binaire(separateur),
                    Rc::new(op1.0),
                    Rc::new(op2.0),
                ),
                op1.1 + op2.1 + 1,
            )
        } else {
            panic!("Expected separator after expression")
        }
    }
    op1
}

// expression X MOD Y
fn expr_mod(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_dive(liste_tokens);

    while liste_tokens.est_mot_cle(TypeMotCle::Mod) {
        liste_tokens.next().unwrap();
        let op2 = expr_dive(liste_tokens);
        op1 = (
            AstOperateurBinaire(AstOperateurBinaireType::Mod, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}

// expression  X \ Y (division  entiere)
fn expr_dive(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_mult(liste_tokens);

    while liste_tokens.est_separateur_pos(DIVE, 0) {
        liste_tokens.next().unwrap();
        let op2 = expr_mult(liste_tokens);
        op1 = (
            AstOperateurBinaire(DivisionEntiere, Rc::new(op1.0), Rc::new(op2.0)),
            op1.1 + op2.1 + 1,
        )
    }
    op1
}

// expression X * Y ou X / Y
fn expr_mult(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_neg(liste_tokens);

    while liste_tokens.est_separateur_pos(FOIS, 0) || liste_tokens.est_separateur_pos(DIVR, 0) {
        let token1 = liste_tokens.next().unwrap();
        let op2 = expr_neg(liste_tokens);
        if let Token::TokenSeparateur(separateur, _) = token1 {
            op1 = (
                AstOperateurBinaire(
                    calcul_type_operation_binaire(separateur),
                    Rc::new(op1.0),
                    Rc::new(op2.0),
                ),
                op1.1 + op2.1 + 1,
            )
        } else {
            panic!("Expected separator after expression")
        }
    }
    op1
}

// expression -X
fn expr_neg(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    if liste_tokens.est_separateur_pos(MOINS, 0) || liste_tokens.est_separateur_pos(PLUS, 0) {
        let mut op1: (AstExpression, u32) = (AstNombreInteger(0), 0);
        while liste_tokens.est_separateur_pos(MOINS, 0) || liste_tokens.est_separateur_pos(PLUS, 0)
        {
            let token1 = liste_tokens.next().unwrap();
            op1 = expr_xor(liste_tokens);
            if let Token::TokenSeparateur(separateur, _) = token1 {
                let type_operateur: AstOperateurUnaireType;
                if separateur == MOINS {
                    type_operateur = AstOperateurUnaireType::Moins;
                } else {
                    type_operateur = AstOperateurUnaireType::Plus;
                }
                op1 = (
                    AstExpression::AstOperateurUnnaire(type_operateur, Rc::new(op1.0)),
                    op1.1 + 1,
                )
            } else {
                panic!("Expected separator after expression")
            }
        }
        op1
    } else {
        expr_xor(liste_tokens)
    }
}

// expression X ^ Y
fn expr_xor(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    let mut op1 = expr_literaux(liste_tokens);

    while liste_tokens.est_separateur_pos(EXP, 0) {
        let token1 = liste_tokens.next().unwrap();
        let op2 = expr_literaux(liste_tokens);
        if let Token::TokenSeparateur(separateur, _) = token1 {
            op1 = (
                AstOperateurBinaire(
                    calcul_type_operation_binaire(separateur),
                    Rc::new(op1.0),
                    Rc::new(op2.0),
                ),
                op1.1 + op2.1 + 1,
            )
        } else {
            panic!("Expected separator after expression")
        }
    }
    op1
}

fn expr_literaux(liste_tokens: &mut TokenIterator) -> (AstExpression, u32) {
    if liste_tokens.est_separateur(PARENTO) {
        let mut nb_token: u32 = 0;
        nb_token += 1;
        liste_tokens.next();
        let res = parsing_expression(liste_tokens);
        nb_token += res.1;
        if liste_tokens.est_separateur(PARENTF) {
            nb_token += 1;
            (res.0, nb_token)
        } else {
            panic!("parenthese manquante: {:?}", liste_tokens);
        }
    } else if liste_tokens.est_identifiant() {
        if let Token::TokenIdentifiant(ident, _) = liste_tokens.next().unwrap() {
            let mut nb_token: u32 = 1;
            let mut liste_expressions: Vec<AstExpression> = Vec::new();

            nb_token += analyse_parenthese(liste_tokens, &mut liste_expressions);

            if liste_expressions.is_empty() {
                return (AstIdentifiant(ident.clone()), 1);
            } else {
                return (
                    AstFonction(AstNomFonction(ident.clone()), liste_expressions),
                    nb_token,
                );
            }
        } else {
            panic!("identifiant inconnu");
        }
    } else if liste_tokens.est_nombre() {
        if let TokenNombre(nombrei16, nombrei32, nombref32, nombref64, type_nombre, _) =
            liste_tokens.next().unwrap()
        {
            match type_nombre {
                Entier => (AstNombreInteger(nombrei16), 1),
                Long => (AstExpression::AstNombreLong(nombrei32), 1),
                Single => (AstExpression::AstNombreSingle(nombref32), 1),
                TypeNombre::Double => (AstExpression::AstNombreDouble(nombref64), 1),
            }
        } else {
            panic!("nombre inconnu: {:?}", liste_tokens.get());
        }
    } else if liste_tokens.est_chaine() {
        if let Token::TokenChaine(chaine, _) = liste_tokens.next().unwrap() {
            return (AstExpression::AstChaine(chaine.clone()), 1);
        } else {
            panic!("chaine inconnue: {:?}", liste_tokens.get());
        }
    } else if liste_tokens.est_mot_cle_fonction() {
        if let Token::TokenMotReserve(ident, _) = liste_tokens.next().unwrap() {
            let mut nb_token: u32 = 1;
            let mut liste_expressions: Vec<AstExpression> = Vec::new();

            nb_token += analyse_parenthese(liste_tokens, &mut liste_expressions);
            return (
                AstFonction(AstNomMethode::AstNomReserve(ident), liste_expressions),
                nb_token,
            );
        } else {
            panic!("identifiant inconnu");
        }
    } else {
        panic!(
            "expression inconnue: {:?} (ligne={:?})",
            liste_tokens.get(),
            liste_tokens
        );
    }
}

fn analyse_parenthese(
    liste_tokens: &mut TokenIterator,
    liste_expressions: &mut Vec<AstExpression>,
) -> u32 {
    let mut nb_token: u32 = 0;
    if liste_tokens.est_separateur(PARENTO) {
        nb_token += 1;
        liste_tokens.next();
        loop {
            let res = parsing_expression(liste_tokens);
            nb_token += res.1;
            liste_expressions.push(res.0);
            if liste_tokens.est_separateur(VIRGULE) {
                nb_token += 1;
                liste_tokens.next();
            } else {
                break;
            }
        }
        if liste_tokens.est_separateur(PARENTF) {
            nb_token += 1u32;
            liste_tokens.next();
        } else {
            panic!("parenthèse fermante attendue");
        }
    }
    nb_token
}

fn calcul_type_operation_binaire(type_operation: TypeSeparateur) -> AstOperateurBinaireType {
    match type_operation {
        PLUS => Plus,
        MOINS => Moins,
        FOIS => Multiplication,
        DIVR => DivisionReel,
        DIVE => DivisionEntiere,
        SUP => Superieur,
        SUPE => SuperieurEgal,
        INF => Inferieur,
        INFE => InferieurEgal,
        DIFF => Different,
        EQU => Egal,
        EXP => Exponentiel,
        _ => {
            panic!("unsupported type separateur: {:?}", type_operation);
        }
    }
}

#[cfg(test)]
mod tests;
