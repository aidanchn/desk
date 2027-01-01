use egui::{
    Align::{Center, Max},
    Image, Layout, Pos2, Rect, Vec2,
};

#[derive(Default)]
pub struct Website {
    clicked: bool,
}

impl Website {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Default::default()
    }
}

impl eframe::App for Website {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui_extras::install_image_loaders(ui.ctx());
        egui::CentralPanel::default().show(ui, |ui| {
            let initial_size = ui.available_size();

            let max_size = if initial_size.x * 0.8 <= 1250.0 {
                Vec2 {
                    x: initial_size.x * 0.8,
                    y: initial_size.y * 0.5,
                }
            } else {
                Vec2 {
                    x: 1250.0,
                    y: initial_size.y * 0.5,
                }
            };

            let max_size2 = if initial_size.x * 0.8 <= 250.0 {
                Vec2 {
                    x: initial_size.x * 0.8,
                    y: initial_size.y * 0.1,
                }
            } else {
                Vec2 {
                    x: 250.0,
                    y: initial_size.y * 0.1,
                }
            };
            Image::new(egui::include_image!("../assets/desk.jpg"))
                .corner_radius(10.0)
                .max_size(max_size)
                .paint_at(
                    ui,
                    Rect {
                        min: Pos2 {
                            x: initial_size.x / 2.0 - max_size.x / 2.0,
                            y: initial_size.y / 2.0 - max_size.y / 2.0,
                        },
                        max: Pos2 {
                            x: initial_size.x / 2.0 + max_size.x / 2.0,
                            y: initial_size.y / 2.0 + max_size.y / 2.0,
                        },
                    },
                );

            let endx = initial_size.x / 2.0 + max_size.x / 2.0;
            let endy = initial_size.y / 2.0 + max_size.y / 2.0;

            Image::new(egui::include_image!("../assets/drawer.png"))
                .max_size(max_size2)
                .paint_at(
                    ui,
                    Rect {
                        min: Pos2 {
                            x: endx - max_size2.x,
                            y: endy,
                        },
                        max: Pos2 {
                            x: endx,
                            y: endy + max_size2.y,
                        },
                    },
                );

            ui.with_layout(Layout::top_down(Center), |ui| {
                ui.add_space(initial_size.y * 0.75);
                ui.allocate_ui_with_layout(Vec2 { x: max_size.x, y: 20.0 }, Layout::top_down(Max), |ui|    {
                    ui.add_space(40.0);
                    ui.with_layout(Layout::right_to_left(Center), |ui|  {
                        ui.add_space(50.0);
                        let mut text = format!("What is in this drawer?\nClick me to find out!");
                        if self.clicked {
                            text = "It is a wild Ferris!".to_owned();
                        }
                        let button = ui.add(egui::Button::new(text));
                        if button.clicked() || self.clicked   {
                            Image::new(egui::include_image!("../assets/ferris.svg"))
                            .max_size(max_size2)
                            .paint_at(
                                ui,
                                Rect {
                                    min: Pos2 {
                                        x: endx - max_size2.x - 250.0,
                                        y: endy,
                                    },
                                    max: Pos2 {
                                        x: endx - 250.0,
                                        y: endy + max_size2.y,
                                    },
                                },
                            );
                            self.clicked = true;
                        }
                    });
                })
            });

            ui.with_layout(egui::Layout::bottom_up(Center), |ui| {
                egui::warn_if_debug_build(ui);
            });
        });
    }
}
