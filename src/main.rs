use dpc::{ir, wir};

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let input_file = args.get(1).unwrap();
    let input_string = std::fs::read_to_string(input_file).unwrap();
    let pr = ir::Deserial::deserialize(&input_string).unwrap();
    let output_string = ir::Serial::serialize(&pr);
    print!("{}", output_string);
    let prg = wir::wkng::weaken(&pr);
    println!("{:#?}", prg);
}
