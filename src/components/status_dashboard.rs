use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;

/// ログカードをレンダリングするヘルパーコンポーネント
#[component]
fn LogCard(log: WorkLog, users_list: Vec<User>) -> Element {
    let user = users_list.iter().find(|u| u.id == log.user_id).cloned();
    let user_name = user.map(|u| u.name).unwrap_or_else(|| "不明".to_string());
    let log_id = log.id.clone();
    let task_name = log.task_name.clone();
    let description = log.description.clone();
    let project = log.project.clone();
    let category = log.category.clone();
    let start_time = log.start_time;
    let end_time = log.end_time;
    let estimated_hours = log.estimated_hours;
    let actual_hours = log.actual_hours;
    let tags = log.get_tags();
    let progress = log.calculate_progress();
    let has_end_time = end_time.is_some();
    let end_time_str = end_time.map(|t| t.format("%H:%M").to_string());
    let has_actual = actual_hours.is_some();
    let has_progress = progress.is_some();
    let prog_val = progress.unwrap_or(0.0);

    rsx! {
        div {
            class: "p-4 hover:bg-gray-50",

            div { class: "flex justify-between items-start mb-2",
                div {
                    div { class: "font-bold text-lg", "{task_name}" }
                    div { class: "text-sm text-gray-600", "担当: {user_name}" }
                }
                div { class: "text-right",
                    div { class: "text-sm text-gray-600",
                        "{start_time.format(\"%H:%M\")} 開始"
                    }
                    if has_end_time {
                        div { class: "text-sm text-gray-600",
                            "{end_time_str.unwrap()} 終了"
                        }
                    }
                }
            }

            div { class: "text-sm text-gray-700 mb-2",
                "{description}"
            }

            div { class: "flex flex-wrap gap-2 mb-2",
                span {
                    class: "px-2 py-1 bg-blue-100 text-blue-800 rounded text-xs font-semibold",
                    "{project}"
                }
                span {
                    class: "px-2 py-1 bg-purple-100 text-purple-800 rounded text-xs font-semibold",
                    "{category}"
                }

                for tag in tags {
                    span {
                        class: "px-2 py-1 bg-gray-100 text-gray-700 rounded text-xs",
                        "#{tag}"
                    }
                }
            }

            div { class: "flex items-center gap-4 text-sm",
                div {
                    span { class: "text-gray-600", "見積: " }
                    span { class: "font-semibold", "{estimated_hours:.1}h" }
                }

                if has_actual {
                    div {
                        span { class: "text-gray-600", "実績: " }
                        span { class: "font-semibold", "{actual_hours.unwrap():.1}h" }
                    }

                    if has_progress {
                        div { class: "flex items-center gap-2",
                            div { class: "w-24 bg-gray-200 rounded-full h-2",
                                div {
                                    class: if prog_val > 100.0 { "bg-red-600 h-2 rounded-full" } else { "bg-green-600 h-2 rounded-full" },
                                    style: "width: {if prog_val > 100.0 { 100.0 } else { prog_val }}%"
                                }
                            }
                            span {
                                class: if prog_val > 100.0 { "text-red-600 font-semibold" } else { "text-green-600 font-semibold" },
                                "{prog_val:.0}%"
                            }
                        }
                    }
                } else {
                    span { class: "px-2 py-1 bg-yellow-100 text-yellow-800 rounded text-xs font-semibold",
                        "作業中"
                    }
                }
            }
        }
    }
}

/// ユーザーカードをレンダリングするヘルパーコンポーネント
#[component]
fn UserCard(
    user: User,
    work_logs: Vec<WorkLog>,
    mut selected_user: Signal<Option<String>>,
) -> Element {
    let (task_count, total_estimated, total_actual) = {
        let user_logs: Vec<_> = work_logs.iter().filter(|log| log.user_id == user.id).collect();
        let task_count = user_logs.len() as i32;
        let total_estimated: f64 = user_logs.iter().map(|log| log.estimated_hours).sum();
        let total_actual: f64 = user_logs.iter().filter_map(|log| log.actual_hours).sum();
        (task_count, total_estimated, total_actual)
    };

    let completion_rate = if total_estimated > 0.0 {
        (total_actual / total_estimated) * 100.0
    } else {
        0.0
    };

    let user_id_val = user.id.clone();
    let user_name_val = user.name.clone();
    let user_dept_val = user.department.clone();

    rsx! {
        div {
            class: "bg-white shadow-md rounded p-4 hover:shadow-lg cursor-pointer",
            onclick: move |_| {
                let id = user_id_val.clone();
                selected_user.set(Some(id));
            },

            div { class: "flex justify-between items-start mb-3",
                div {
                    div { class: "font-bold text-lg", "{user_name_val}" }
                    div { class: "text-sm text-gray-600", "{user_dept_val}" }
                }
                span {
                    class: if task_count > 0 { "px-2 py-1 bg-green-100 text-green-800 rounded text-xs font-semibold" } else { "px-2 py-1 bg-gray-100 text-gray-800 rounded text-xs font-semibold" },
                    "{task_count}件"
                }
            }

            div { class: "space-y-2",
                div { class: "flex justify-between text-sm",
                    span { class: "text-gray-600", "見積時間:" }
                    span { class: "font-semibold", "{total_estimated:.1}h" }
                }

                div { class: "flex justify-between text-sm",
                    span { class: "text-gray-600", "実績時間:" }
                    span { class: "font-semibold", "{total_actual:.1}h" }
                }

                if total_estimated > 0.0 {
                    div {
                        div { class: "text-xs text-gray-600 mb-1", "達成率" }
                        div { class: "w-full bg-gray-200 rounded-full h-2.5",
                            div {
                                class: if completion_rate > 100.0 { "bg-red-600 h-2.5 rounded-full" } else if completion_rate > 80.0 { "bg-green-600 h-2.5 rounded-full" } else { "bg-yellow-600 h-2.5 rounded-full" },
                                style: "width: {if completion_rate > 100.0 { 100.0 } else { completion_rate }}%"
                            }
                        }
                        div { class: "text-xs text-right mt-1", "{completion_rate:.0}%" }
                    }
                }
            }
        }
    }
}

/// 他人のステータス確認ダッシュボード
#[component]
pub fn StatusDashboard() -> Element {
    let mut users = use_signal(|| Vec::<User>::new());
    let mut all_work_logs = use_signal(|| Vec::<WorkLog>::new());
    let mut selected_user = use_signal(|| None::<String>);
    let mut filter_date = use_signal(|| chrono::Utc::now().naive_utc().date());

    // データをロード
    use_effect(move || {
        spawn(async move {
            if let Ok(user_data) = get_users().await {
                users.set(user_data);
            }

            if let Ok(logs) = get_all_work_logs().await {
                all_work_logs.set(logs);
            }
        });
    });

    // フィルタリングされた工数ログ
    let filtered_logs = move || -> Vec<WorkLog> {
        let logs = all_work_logs();
        let date = filter_date();

        let mut result: Vec<WorkLog> = if let Some(user_id) = selected_user() {
            logs.into_iter()
                .filter(|log| log.user_id == user_id)
                .collect()
        } else {
            logs
        };

        result.retain(|log| log.start_time.date() == date);
        result.sort_by(|a, b| b.start_time.cmp(&a.start_time));
        result
    };

    rsx! {
        div { class: "container mx-auto p-6",
            h1 { class: "text-3xl font-bold mb-6", "ステータスダッシュボード" }

            div { class: "mb-6 flex gap-4",
                // 日付フィルター
                div {
                    label { class: "block text-gray-700 text-sm font-bold mb-2",
                        "日付"
                    }
                    input {
                        class: "shadow appearance-none border rounded py-2 px-3 text-gray-700",
                        r#type: "date",
                        value: "{filter_date()}",
                        oninput: move |evt| {
                            if let Ok(date) = chrono::NaiveDate::parse_from_str(&evt.value(), "%Y-%m-%d") {
                                filter_date.set(date);
                            }
                        }
                    }
                }

                // ユーザーフィルター
                div {
                    label { class: "block text-gray-700 text-sm font-bold mb-2",
                        "ユーザー"
                    }
                    select {
                        class: "shadow appearance-none border rounded py-2 px-3 text-gray-700",
                        value: "{selected_user().unwrap_or_default()}",
                        onchange: move |evt| {
                            let val = evt.value();
                            selected_user.set(if val.is_empty() { None } else { Some(val) });
                        },
                        option { value: "", "全員" }
                        for user in users() {
                            option { value: "{user.id}", "{user.name}" }
                        }
                    }
                }
            }

            // ユーザー稼働サマリー
            div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 mb-6",
                for user in users() {
                    UserCard { key: "{user.id}", user: user.clone(), work_logs: all_work_logs(), selected_user }
                }
            }

            // 工数ログ詳細
            div { class: "bg-white shadow-md rounded overflow-hidden",
                h2 { class: "text-xl font-bold p-4 bg-gray-100", "タスク詳細" }

                if filtered_logs().is_empty() {
                    div { class: "p-8 text-center text-gray-500",
                        "該当するタスクがありません"
                    }
                } else {
                    div { class: "divide-y divide-gray-200",
                        for log in filtered_logs() {
                            LogCard { key: "{log.id}", log: log.clone(), users_list: users() }
                        }
                    }
                }
            }
        }
    }
}
