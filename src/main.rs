use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let wuerfel = &args[1];
    let anzahl: u32 = args[2].parse().unwrap();
    let seiten: u32 = match wuerfel.as_str() {
    "--d4" => 4,
    "--d6" => 6,
    "--d8" => 8,
    "--d10" => 10,
    "--d12" => 12,
    "--d20" => 20,
    "--d100" => 100,
     _ => {
        println!("not existing");
        return;
    }
};

println!("Würfel: {}", wuerfel);
    println!("Würfel: {}", wuerfel);
    println!("Anzahl: {}", anzahl);

   for _ in 0..anzahl {
    let wurf: u32 = rand::random_range(1..=seiten);
    println!("{}", wurf)
   }
}