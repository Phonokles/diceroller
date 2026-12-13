use std::env;

use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Block;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        tui();
    } else {
        cli(args);
    }
}

fn tui() {
    let mut terminal = ratatui::init();

    loop {
        terminal
            .draw(|frame| {
                let [oben, dock] =
                    Layout::vertical([Constraint::Min(0), Constraint::Length(7)]).areas(frame.area());
                let [mitte, seite] =
                    Layout::horizontal([Constraint::Min(0), Constraint::Length(12)]).areas(oben);

                frame.render_widget(Block::bordered().title("ergebnisse"), mitte);
                frame.render_widget(Block::bordered().title("anzahl"), seite);
                frame.render_widget(Block::bordered().title("dock"), dock);
            })
            .unwrap();

        if let Event::Key(taste) = event::read().unwrap() {
            if taste.code == KeyCode::Char('q') {
                break;
            }
        }
    }
     ratatui::restore();
}
fn cli(args: Vec<String>) {
    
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