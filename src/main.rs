use std::env;
use std::io::stdout;

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::Stylize;
use ratatui::widgets::{Block, Paragraph, Wrap};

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
    let wuerfel = [4, 6, 8, 10, 12, 20, 100];
    execute!(stdout(), EnableMouseCapture).unwrap();
    let mut gewaehlt: i32 = 1;
    let mut welcher_wuerfel: usize = 5;
    let mut dock_felder = [Rect::default(); 7];
    let mut anzahl_bereich = Rect::default();
    let mut ergebnisse: Vec<i32> = Vec::new();

    loop {
        terminal
            .draw(|frame| {
                let [oben, dock] = Layout::vertical([Constraint::Min(0), Constraint::Length(7)])
                    .areas(frame.area());
                let [mitte, seite] =
                    Layout::horizontal([Constraint::Min(0), Constraint::Length(12)]).areas(oben);

                anzahl_bereich = seite;
                                let rahmen = Block::bordered().title("ergebnisse");
                let innen = rahmen.inner(mitte);
                frame.render_widget(rahmen, mitte);

                let mut text = String::new();
                let mut summe = 0;
                for zahl in &ergebnisse {
                    text.push_str(&zahl.to_string());
                    text.push_str("   ");
                    summe += zahl;
                }
                if ergebnisse.len() > 1 {
                    text.push_str("\n\nsumme: ");
                    text.push_str(&summe.to_string());
                }
                let anzeige = Paragraph::new(text).centered().wrap(Wrap { trim: true });
                frame.render_widget(anzeige, innen);

                let rahmen = Block::bordered().title("anzahl");
                let innen = rahmen.inner(seite);
                frame.render_widget(rahmen, seite);

                let felder: [_; 7] = Layout::vertical([Constraint::Fill(1); 7]).areas(innen);
                for i in 0..7 {
                    let zahl = gewaehlt + i as i32 - 3;
                    if zahl < 1 {
                        continue;
                    }
                    let mut text = Paragraph::new(zahl.to_string()).centered();
                    if i == 3 {
                        text = text.bold();
                    }
                    frame.render_widget(text, felder[i]);
                }

                let rahmen = Block::bordered().title("dock");
                let innen = rahmen.inner(dock);
                frame.render_widget(rahmen, dock);

                let felder: [_; 7] = Layout::horizontal([Constraint::Fill(1); 7]).areas(innen);
                for i in 0..7 {
                    let mut zahl = Paragraph::new(wuerfel[i].to_string()).centered();
                    if i == welcher_wuerfel {
                        zahl = zahl.bold();
                    }
                    frame.render_widget(zahl, felder[i]);
                }
                dock_felder = felder;
            })
            .unwrap();

        match event::read().unwrap() {
            Event::Key(taste) => {
                if taste.code == KeyCode::Char('q') {
                    break;
                }
                if taste.code == KeyCode::Char(' '){
                    ergebnisse.clear();
                    for _ in 0..gewaehlt {
                        let wurf = rand:: random_range(1..=wuerfel[welcher_wuerfel]);
                        ergebnisse.push(wurf)
                    }
                }
            }
            Event::Mouse(maus) => {
                let wo = Position::new(maus.column, maus.row);
                if maus.kind == MouseEventKind::ScrollDown && anzahl_bereich.contains(wo){
                    gewaehlt += 1;
                }
                if maus.kind == MouseEventKind::ScrollUp && gewaehlt > 1 && anzahl_bereich.contains(wo) {
                    gewaehlt -= 1;
                }
                if maus.kind == MouseEventKind::Down(MouseButton::Left){
                    let wo = Position::new(maus.column, maus.row);
                    for i in 0..7 {
                        if dock_felder[i].contains(wo){
                            welcher_wuerfel = i;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    execute!(stdout(), DisableMouseCapture).unwrap();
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
    println!("Anzahl: {}", anzahl);

    for _ in 0..anzahl {
        let wurf: u32 = rand::random_range(1..=seiten);
        println!("{}", wurf)
    }
}