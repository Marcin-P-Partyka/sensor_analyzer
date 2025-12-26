use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints};
use rfd::FileDialog;

#[derive(Default)]
struct App {
    file_path: Option<String>,
    // prosta wersja: dwie kolumny liczbowe: time, value
    time: Vec<f64>,
    value: Vec<f64>,
    error: Option<String>,
}

impl App {
    fn load_csv(&mut self, path: &std::path::Path) {
        self.error = None;
        self.time.clear();
        self.value.clear();

        let mut rdr = match csv::ReaderBuilder::new()
         .has_headers(true)
            .from_path(path)
        {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(format!("Nie mogę otworzyć CSV: {e}"));
                return;
            }
        };

        for (i, row) in rdr.records().enumerate() {
            let row = match row {
                Ok(r) => r,
                Err(e) => {
                    self.error = Some(format!("Błąd CSV w wierszu {}: {e}", i + 1));
                    return;
                }
            };

            // Zakładamy, że pierwsze 2 kolumny to liczby: time,value
            let t: f64 = match row.get(0).unwrap_or("").trim().parse() {
                Ok(v) => v,
                Err(_) => continue, // pomijamy złe wiersze na start
            };
            let y: f64 = match row.get(1).unwrap_or("").trim().parse() {
                Ok(v) => v,
                Err(_) => continue,
            };

            self.time.push(t);
            self.value.push(y);
        }

        self.file_path = Some(path.display().to_string());
    }

    fn open_file(&mut self) {
        if let Some(path) = FileDialog::new()
            .add_filter("CSV", &["csv"])
            .pick_file()
        {
            self.load_csv(&path);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open CSV…").clicked() {
                    self.open_file();
                }
                if let Some(p) = &self.file_path {
                    ui.label(format!("Plik: {p}"));
                } else {
                    ui.label("Brak pliku");
                }
            });

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Sensor Analyzer (Rust + egui)");

            if self.time.is_empty() {
                ui.label("Wczytaj CSV z dwiema kolumnami liczbowymi: time,value (z nagłówkiem).");
                return;
            }

            // Wykres
            let points: PlotPoints = self
                .time
                .iter()
                .zip(self.value.iter())
                .map(|(t, y)| [*t, *y])
                .collect();

            Plot::new("plot")
                .height(300.0)
                .show(ui, |plot_ui| {
                    plot_ui.line(Line::new(points));
                });

            ui.separator();

            // Mini-tabela podglądu (pierwsze 20 wierszy)
            ui.label("Podgląd (pierwsze 20 wierszy):");
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                egui::Grid::new("grid").striped(true).show(ui, |ui| {
                    ui.strong("time");
                    ui.strong("value");
                    ui.end_row();

                    let n = self.time.len().min(20);
                    for i in 0..n {
                        ui.label(format!("{:.6}", self.time[i]));
                        ui.label(format!("{:.6}", self.value[i]));
                        ui.end_row();
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Sensor Analyzer",
        options,
        Box::new(|_cc| Ok(Box::<App>::default())),
    )
}

