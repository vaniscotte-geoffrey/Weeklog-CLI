use clap::{Args, Parser, Subcommand};

mod model;
mod storage;
mod ui;
mod utils;

use dialoguer::Input;
use model::Task;
use storage::Storage;
use ui::edit_tasks;
use utils::resolve_date_from_options;

#[derive(Parser)]
#[command(name = "weeklog")]
#[command(about = "Gère les rapports de tâches hebdomadaires", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add(DateOption),
    List(DateOption),
    Edit(DateOption),
    Report(DateOption),
}

#[derive(Args)]
struct DateOption {
    #[arg(long)]
    date: Option<String>,
    #[arg(long)]
    day: Option<String>,
}

fn main() {
    let cli = Cli::parse();
    let storage = Storage::new("/home/geoffrey/.weeklog");

    match cli.command {
        Commands::Add(args) => {
            let theme = dialoguer::theme::ColorfulTheme::default();

            let date = resolve_date_from_options(args.date.clone(), args.day.clone())
                .unwrap_or_else(|| chrono::Local::now().date_naive());

            println!("Ajouter un log pour le {}", date.format("%d/%m/%Y"));

            let project: String = Input::with_theme(&theme)
                .with_prompt("Nom du projet")
                .interact_text()
                .unwrap();

            let description: String = Input::with_theme(&theme)
                .with_prompt("Description")
                .interact_text()
                .unwrap();

            // Calcul du total déjà loggué
            let logged_today: f32 = storage
                .get_tasks_for_date(date)
                .iter()
                .map(|t| t.time)
                .sum();

            let remaining = (7.0 - logged_today).max(0.0);

            let time: f32 = Input::with_theme(&theme)
                .with_prompt(format!("Nombre d'heures ({:.1}h restant)", remaining))
                .validate_with(|input: &String| -> Result<(), &str> {
                    input
                        .parse::<f32>()
                        .map(|v| if v > 0.0 { Ok(()) } else { Err("Doit être > 0") })
                        .unwrap_or(Err("Entrer un nombre valide"))
                })
            .interact_text()
                .unwrap()
                .parse()
                .unwrap();

            let date = resolve_date_from_options(args.date, args.day)
                .unwrap_or_else(|| chrono::Local::now().date_naive());

            let task = Task {
                project,
                description,
                time,
                date,
            };


            storage.add_task(&task).unwrap();
            println!("✅ Tâche ajoutée pour le {}", date);
        }
        Commands::List(opt) => {
            let date = resolve_date_from_options(opt.date, opt.day)
                .unwrap_or_else(|| chrono::Local::now().date_naive());
            let tasks = storage.get_tasks_for_date(date);
            for task in tasks {
                println!("[{}h] {}: {}", task.time, task.project, task.description);
            }
        }
        Commands::Edit(opt) => {
            let date = resolve_date_from_options(opt.date, opt.day)
                .unwrap_or_else(|| chrono::Local::now().date_naive());
            let mut tasks = storage.get_tasks_for_date(date);
            let changed = edit_tasks(&mut tasks);
            if changed {
                storage.save_tasks_for_date(date, &tasks).unwrap();
            }
        }
        Commands::Report(opt) => {
            let date = resolve_date_from_options(opt.date, opt.day)
                .unwrap_or_else(|| chrono::Local::now().date_naive());
            let week = utils::get_week_dates(date);
            let mut all_tasks = vec![];
            for d in week {
                all_tasks.extend(storage.get_tasks_for_date(d));
            }
            utils::generate_report(all_tasks);
        }
    }
}

