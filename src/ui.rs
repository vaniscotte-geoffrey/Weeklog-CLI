use crate::model::Task;
use dialoguer::{theme::ColorfulTheme, Input, Select};

pub fn edit_tasks(tasks: &mut Vec<Task>) -> bool {
    if tasks.is_empty() {
        println!("Aucune tâche à éditer.");
        return false;
    }

    loop {
        let options: Vec<String> = tasks
            .iter()
            .map(|t| format!("[{:.1}h] {}: {}", t.time, t.project, t.description))
            .collect();

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Sélectionne une tâche à modifier (ESC pour valider ou Ctrl+C pour quitter)")
            .items(&options)
            .default(0)
            .interact_opt()
            .unwrap();

        match selection {
            Some(index) => {
                let action = Select::with_theme(&ColorfulTheme::default())
                    .with_prompt("Que faire avec cette tâche ?")
                    .items(&["✏️  Modifier", "🗑️  Supprimer", "↩️  Retour"])
                    .default(0)
                    .interact()
                    .unwrap();

                match action {
                    0 => {
                        // Modifier la description
                        let new_desc: String = Input::with_theme(&ColorfulTheme::default())
                            .with_prompt("Nouvelle description")
                            .with_initial_text(&tasks[index].description)
                            .interact_text()
                            .unwrap();

                        // Modifier le nombre d'heures
                        let new_time: f32 = Input::with_theme(&ColorfulTheme::default())
                            .with_prompt("Nombre d'heures")
                            .with_initial_text(tasks[index].time.to_string())
                            .interact_text()
                            .unwrap();

                        tasks[index].description = new_desc;
                        tasks[index].time = new_time;
                    }
                    1 => {
                        tasks.remove(index);
                        if tasks.is_empty() {
                            println!("Toutes les tâches ont été supprimées.");
                            return true;
                        }
                    }
                    _ => continue,
                }
            }
            None => {
                // L'utilisateur a appuyé sur ESC / Ctrl+C
                break;
            }
        }
    }

    true
}

