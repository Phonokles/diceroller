use std::env;
use std::io::stdout;

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Constraint, Flex, Layout, Position, Rect};
use ratatui::style::Stylize;
use ratatui::widgets::{Block, Paragraph};

const ZIFFERN: [[&str; 5]; 10] = [
    ["###", "# #", "# #", "# #", "###"],
    [" # ", "## ", " # ", " # ", "###"],
    ["###", "  #", "###", "#  ", "###"],
    ["###", "  #", "###", "  #", "###"],
    ["# #", "# #", "###", "  #", "  #"],
    ["###", "#  ", "###", "  #", "###"],
    ["###", "#  ", "###", "# #", "###"],
    ["###", "  #", "  #", "  #", "  #"],
    ["###", "# #", "###", "# #", "###"],
    ["###", "# #", "###", "  #", "###"],
];

fn gross(zahl: i32, s: usize) -> String {
    let mut text = String::new();
    let ziffern = zahl.to_string();
    for zeile in 0..5 {
        let mut reihe = String::new();
        for ziffer in ziffern.chars() {
            let nummer = ziffer.to_digit(10).unwrap() as usize;
            for pixel in ZIFFERN[nummer][zeile].chars() {
                let zeichen = if pixel == '#' { "█" } else { " " };
                reihe.push_str(&zeichen.repeat(s * 2));
            }
            reihe.push_str(&" ".repeat(s * 2));
        }
        reihe.truncate(reihe.len() - s * 2);
        for _ in 0..s {
            text.push_str(&reihe);
            text.push('\n');
        }
    }
    text
}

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
    let mut menue_offen = false;
    

    loop {
        terminal
            .draw(|frame| {
                let [oben, dock] = Layout::vertical([Constraint::Min(0), Constraint::Length(7)])
                    .areas(frame.area());
                let [mitte, seite] =
                    Layout::horizontal([Constraint::Min(0), Constraint::Length(12)]).areas(oben);

                anzahl_bereich = seite;

                let mut summe = 0;
                let mut stellen = 1;
                for zahl in &ergebnisse {
                    summe += zahl;
                    let laenge = zahl.to_string().len();
                    if laenge > stellen {
                        stellen = laenge;
                    }
                }
                let rahmen = Block::bordered().title(format!("ergebnisse  summe: {}", summe));
                let innen = rahmen.inner(mitte);
                frame.render_widget(rahmen, mitte);

                let anzahl = ergebnisse.len();
                if anzahl > 0 {
                    let form = (innen.width as f64 / innen.height as f64) / (stellen as f64 * 1.6);
                    let mut spalten = ((anzahl as f64 * form).sqrt().ceil() as usize).clamp(1, anzahl);
                    let mut reihen = anzahl.div_ceil(spalten);

                    let mut zelle_breite = innen.width / spalten as u16;
                    let mut zelle_hoehe = innen.height / reihen as u16;

                    let s_breite = (zelle_breite as f64 * 0.75 / (stellen * 8 - 2) as f64) as usize;
                    let s_hoehe = (zelle_hoehe as f64 * 0.75 / 5.0) as usize;
                    let mut s = s_breite.min(s_hoehe);

                    if s == 0 {
                        s = 1;
                        zelle_breite = stellen as u16 * 8;
                        zelle_hoehe = 6;
                        spalten = ((innen.width / zelle_breite) as usize).clamp(1, anzahl);
                        reihen = anzahl.div_ceil(spalten).min((innen.height / zelle_hoehe) as usize);
                    }
                    let zahl_hoehe = 5 * s as u16;
                    let zeilen = Layout::vertical(vec![Constraint::Length(zelle_hoehe); reihen])
                        .flex(Flex::Center)
                        .split(innen);

                    for r in 0..reihen {
                        let start = r * spalten;
                        let ende = (start + spalten).min(anzahl);
                        let zellen = Layout::horizontal(vec![
                            Constraint::Length(zelle_breite);
                            ende - start
                        ])
                        .flex(Flex::Center)
                        .split(zeilen[r]);

                        for k in start..ende {
                            let zelle = zellen[k - start];
                            let luecke = (zelle.height - zahl_hoehe.min(zelle.height)) / 2;
                            let ziel = Rect::new(
                                zelle.x,
                                zelle.y + luecke,
                                zelle.width,
                                zahl_hoehe.min(zelle.height),
                            );
                            frame.render_widget(
                                Paragraph::new(gross(ergebnisse[k], s)).centered(),
                                ziel,
                            );
                        }
                    }
                }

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
                if taste.code == KeyCode::Char(' ') {
                    ergebnisse.clear();
                    for _ in 0..gewaehlt {
                        let wurf = rand::random_range(1..=wuerfel[welcher_wuerfel]);
                        ergebnisse.push(wurf);
                    }
                }
            }
            Event::Mouse(maus) => {
                let wo = Position::new(maus.column, maus.row);
                if maus.kind == MouseEventKind::ScrollDown && anzahl_bereich.contains(wo) {
                    gewaehlt += 1;
                }
                if maus.kind == MouseEventKind::ScrollUp
                    && gewaehlt > 1
                    && anzahl_bereich.contains(wo)
                {
                    gewaehlt -= 1;
                }
                if maus.kind == MouseEventKind::Down(MouseButton::Left) {
                    for i in 0..7 {
                        if dock_felder[i].contains(wo) {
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