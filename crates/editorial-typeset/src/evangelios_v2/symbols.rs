pub struct PdfSymXObj{pub id:&'static str,pub name:&'static str,pub sw:&'static str,pub path_ops:&'static str}
const S:&[(&str,&str,&str,&str)]=&[
("sym-boat-net","SymSymBoatNet","1.4","3 9 m 21 9 l 18 4 l 6 4 l h S 12 20 m 12 9 l S 12 19 m 18 12 l 12 12 l S 4 6 m 7 8 10 4 13 6 c 16 8 18 4 20 6 c S"),
("sym-mount-wheat","SymSymMountWheat","1.4","3 5 m 10 17 l 15 9 l 18 13 l 21 5 l h S 15 20 m 15 15 l S"),
("sym-lamp-road","SymSymLampRoad","1.4","5 7 m 8 10 16 10 19 7 c 17 4 l 7 4 l h S 12 15 m 12 12 l S 9 18 m 9 20 11 21 12 21 c 13 21 15 20 15 18 c 15 16 13 15 12 15 c 11 15 9 16 9 18 c h S"),
("sym-water-vine","SymSymWaterVine","1.4","4 6 m 7 8 10 4 13 6 c 16 8 18 4 20 6 c S 12 20 m 9 16 8 13 10 11 c 11 10 13 10 14 11 c 16 13 15 16 12 20 c h S 12 11 m 12 7 l S"),
("sym-bread","SymSymBread","1.4","4 10 m 4 16 8 18 12 18 c 16 18 20 16 20 10 c 20 6 l 20 5 19 5 18 5 c 6 5 l 5 5 4 5 4 6 c h S 9 15 m 11 12 l S 14 15 m 16 12 l S"),
("sym-seed","SymSymSeed","1.4","12 4 m 12 14 l S 12 11 m 8 12 6 15 7 19 c 10 18 12 15 12 11 c h S 12 13 m 15 14 17 17 17 20 c 14 19 12 16 12 13 c h S 6 4 m 18 4 l S"),
("sym-door","SymSymDoor","1.4","6 4 m 6 19 l 6 20 7 21 8 21 c 16 21 l 17 21 18 20 18 19 c 18 4 l S 4 4 m 20 4 l S 14 12 m 15 12 l S"),
("sym-staff","SymSymStaff","1.4","10 3 m 10 16 l 10 19 12 20 14 20 c 16 20 17 19 17 17 c S 5 6 m 19 6 l S"),
("sym-table","SymSymTable","1.4","3 15 m 21 15 l S 5 15 m 5 5 l S 19 15 m 19 5 l S 8 18 m 10 19 14 19 16 18 c S"),
("sym-cross","SymSymCross","1.5","12 21 m 12 3 l S 6 15 m 18 15 l S"),
("sym-stone","SymSymStone","1.4","4 6 m 7 17 l 14 19 l 20 13 l 18 6 l h S 7 17 m 13 11 l 20 13 l S 13 11 m 13 6 l S"),
("sym-dove","SymSymDove","1.4","4 9 m 7 9 9 11 11 14 c 12 17 15 18 18 17 c 20 18 l 19 15 l 19 11 16 7 11 6 c 8 6 6 7 4 9 c h S 8 13 m 7 16 9 19 12 19 c S"),
("sym-coin","SymSymCoin","1.4","12 20 m 16 20 20 16 20 12 c 20 8 16 4 12 4 c 8 4 4 8 4 12 c 4 16 8 20 12 20 c h S 12 16 m 14.2 16 16 14.2 16 12 c 16 9.8 14.2 8 12 8 c 9.8 8 8 9.8 8 12 c 8 14.2 9.8 16 12 16 c h S"),
("sym-harvest","SymSymHarvest","1.4","12 3 m 12 19 l S 12 17 m 9 19 l S 12 17 m 15 19 l S 12 13 m 8 15 l S 12 13 m 16 15 l S 12 9 m 8 11 l S 12 9 m 16 11 l S"),
("sym-jar","SymSymJar","1.4","8 20 m 16 20 l S 9 20 m 9 17 l 7 15 6 12 7 8 c 8 4 l 16 4 l 17 8 l 18 12 17 15 15 17 c 15 20 l S 8 10 m 10 11 14 9 16 10 c S"),
("sym-olive","SymSymOlive","1.4","6 5 m 9 10 14 15 19 19 c S 11 11 m 8 12 7 15 9 17 c 11 16 12 13 11 11 c h S 15 15 m 14 18 16 20 19 20 c 18 17 17 15 15 15 c h S 14 9 m 16 10 18 9 18 7 c 17 5 15 5 14 7 c h S"),
("ico-retell","SymIcoRetell","1.4","5 14 m 6 18 10 20 15 19 c 18 16 l S 18 20 m 18 16 l 14 16 l S 19 10 m 18 6 14 4 9 5 c 6 8 l S 6 4 m 6 8 l 10 8 l S"),
("ico-home","SymIcoHome","1.4","4 13 m 12 20 l 20 13 l 20 4 l 4 4 l h S 10 4 m 10 10 l 14 10 l 14 4 l S"),
("ico-book","SymIcoBook","1.4","12 18 m 9 19 6 19 3 18 c 3 5 l 6 6 9 6 12 5 c 15 6 18 6 21 5 c 21 18 l 18 19 15 19 12 18 c h S 12 18 m 12 5 l S"),
("ico-print","SymIcoPrint","1.4","6 15 m 6 20 l 18 20 l 18 15 l S 4 15 m 20 15 l 20 8 l 17 8 l S 4 15 m 4 8 l 7 8 l S 7 10 m 17 10 l 17 4 l 7 4 l h S"),
("mark-shine","SymMarkShine","1.5","12 21 m 14.5 15 l 21 14.5 l 16 10.2 l 17.5 3.5 l 12 7.2 l 6.5 3.5 l 8 10.2 l 3 14.5 l 9.5 15 l h S"),
("mark-question","SymMarkQuestion","1.5","9 16 m 9 18.5 10.5 20 12.5 20 c 14.5 20 16 18.5 16 16.5 c 16 14.2 12 13.2 12 10 c S 12 6 m 12 5 l S"),
("mark-step","SymMarkStep","1.5","4 12 m 20 12 l S 14 18 m 20 12 l 14 6 l S"),
];
pub fn lookup_symbol(id:&str)->Option<PdfSymXObj>{S.iter().find(|r|r.0==id).map(|r|PdfSymXObj{id:r.0,name:r.1,sw:r.2,path_ops:r.3})}
pub fn all_symbols()->impl Iterator<Item=PdfSymXObj>{S.iter().map(|r|PdfSymXObj{id:r.0,name:r.1,sw:r.2,path_ops:r.3})}
