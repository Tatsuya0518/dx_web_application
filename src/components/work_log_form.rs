use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;

/// 工数管理コンポーネント
#[component]
pub fn WorkLogForm(user_id_prop: String) -> Element {
    let user_id = use_signal(|| user_id_prop.clone());
    let mut work_logs = use_signal(|| Vec::<WorkLog>::new());
    let mut show_form = use_signal(|| false);
    let mut task_name = use_signal(|| String::new());
    let mut description = use_signal(|| String::new());
    let mut start_time = use_signal(|| {
        chrono::Utc::now().naive_utc().format("%Y-%m-%dT%H:%M").to_string()
    });
    let mut estimated_hours = use_signal(|| 1.0);
    let mut category = use_signal(|| "開発".to_string());
    let mut project = use_signal(|| String::new());
    let mut tags = use_signal(|| String::new());

    // 工数データをロード
    let load_work_logs = move || {
        let user_id_val = user_id();
        spawn(async move {
            if let Ok(data) = get_work_logs(user_id_val).await {
                work_logs.set(data);
            }
        });
    };

    // 初回ロード
    use_effect({
        move || {
            load_work_logs();
        }
    });

    rsx! {
        div { class: "container mx-auto p-6",
            div { class: "flex justify-between items-center mb-6",
                h1 { class: "text-3xl font-bold", "工数管理" }
                button {
                    class: "bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded",
                    onclick: move |_| show_form.set(!show_form()),
                    if show_form() { "キャンセル" } else { "新規タスク登録" }
                }
            }

            // 新規登録フォーム
            if show_form() {
                div { class: "bg-white shadow-md rounded px-8 pt-6 pb-8 mb-6",
                    h2 { class: "text-xl font-bold mb-4", "新しいタスクを登録" }

                    div { class: "grid grid-cols-2 gap-4",
                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "タスク名"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "text",
                                value: "{task_name}",
                                oninput: move |evt| task_name.set(evt.value()),
                                placeholder: "タスク名を入力"
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "プロジェクト"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "text",
                                value: "{project}",
                                oninput: move |evt| project.set(evt.value()),
                                placeholder: "プロジェクト名を入力"
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "カテゴリ"
                            }
                            select {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                value: "{category}",
                                onchange: move |evt| category.set(evt.value()),
                                option { value: "開発", "開発" }
                                option { value: "会議", "会議" }
                                option { value: "レビュー", "レビュー" }
                                option { value: "設計", "設計" }
                                option { value: "テスト", "テスト" }
                                option { value: "ドキュメント", "ドキュメント" }
                                option { value: "その他", "その他" }
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "見積もり時間"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "number",
                                step: "0.5",
                                min: "0",
                                value: "{estimated_hours}",
                                oninput: move |evt| {
                                    if let Ok(val) = evt.value().parse::<f64>() {
                                        estimated_hours.set(val);
                                    }
                                },
                                placeholder: "見積もり時間（時間）"
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "開始時刻"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "datetime-local",
                                value: "{start_time}",
                                oninput: move |evt| start_time.set(evt.value())
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "タグ（カンマ区切り）"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "text",
                                value: "{tags}",
                                oninput: move |evt| tags.set(evt.value()),
                                placeholder: "例: バグ修正, 緊急"
                            }
                        }
                    }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2",
                            "説明"
                        }
                        textarea {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            rows: "3",
                            value: "{description}",
                            oninput: move |evt| description.set(evt.value()),
                            placeholder: "タスクの詳細説明"
                        }
                    }

                    button {
                        class: "bg-green-500 hover:bg-green-700 text-white font-bold py-2 px-4 rounded",
                        onclick: move |_| {
                            let user_id_val = user_id();
                            let task_name_val = task_name();
                            let description_val = description();
                            let start_time_val = start_time();
                            let estimated_hours_val = estimated_hours();
                            let category_val = category();
                            let project_val = project();
                            let tags_val = tags();

                            spawn(async move {
                                if let Ok(start_dt) = chrono::NaiveDateTime::parse_from_str(&start_time_val, "%Y-%m-%dT%H:%M") {
                                    let tag_list: Vec<String> = tags_val
                                        .split(',')
                                        .map(|s| s.trim().to_string())
                                        .filter(|s| !s.is_empty())
                                        .collect();

                                    let data = CreateWorkLog {
                                        user_id: user_id_val,
                                        task_name: task_name_val,
                                        description: description_val,
                                        start_time: start_dt,
                                        estimated_hours: estimated_hours_val,
                                        category: category_val,
                                        project: project_val,
                                        tags: tag_list,
                                    };

                                    if let Ok(_) = create_work_log(data).await {
                                        show_form.set(false);
                                        task_name.set(String::new());
                                        description.set(String::new());
                                        project.set(String::new());
                                        tags.set(String::new());
                                        load_work_logs();
                                    }
                                }
                            });
                        },
                        "登録"
                    }
                }
            }

            // 工数一覧テーブル
            div { class: "bg-white shadow-md rounded overflow-hidden",
                table { class: "min-w-full",
                    thead { class: "bg-gray-200",
                        tr {
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "タスク名"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "プロジェクト"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "カテゴリ"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "開始時刻"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "見積/実績"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "進捗"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "アクション"
                            }
                        }
                    }
                    tbody { class: "bg-white divide-y divide-gray-200",
                        for log in work_logs() {
                            tr { key: "{log.id}",
                                td { class: "px-6 py-4",
                                    div {
                                        div { class: "font-medium", "{log.task_name}" }
                                        div { class: "text-sm text-gray-500", "{log.description}" }
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    "{log.project}"
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    span {
                                        class: "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-blue-100 text-blue-800",
                                        "{log.category}"
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    "{log.start_time.format(\"%Y-%m-%d %H:%M\")}"
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    div {
                                        div { "見積: {log.estimated_hours:.1}h" }
                                        {log.actual_hours.map(|actual| rsx! {
                                            div { class: "text-sm text-gray-500", "実績: {actual:.1}h" }
                                        })}
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    {log.calculate_progress().map(|progress| rsx! {
                                        div { class: "flex items-center",
                                            div { class: "w-full bg-gray-200 rounded-full h-2.5 mr-2",
                                                div {
                                                    class: if progress > 100.0 { "bg-red-600 h-2.5 rounded-full" } else { "bg-green-600 h-2.5 rounded-full" },
                                                    style: "width: {if progress > 100.0 { 100.0 } else { progress }}%"
                                                }
                                            }
                                            span { class: "text-sm", "{progress:.0}%" }
                                        }
                                    }).unwrap_or_else(|| rsx! {
                                        span { class: "text-gray-400", "未完了" }
                                    })}
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    if log.end_time.is_none() {
                                        button {
                                            class: "bg-green-500 hover:bg-green-700 text-white text-xs font-bold py-1 px-3 rounded",
                                            onclick: move |_| {
                                                let id = log.id.clone();
                                                spawn(async move {
                                                    let end_time = chrono::Utc::now().naive_utc();
                                                    if let Ok(_) = complete_work_log(id, end_time).await {
                                                        load_work_logs();
                                                    }
                                                });
                                            },
                                            "完了"
                                        }
                                    } else {
                                        span { class: "text-green-600 font-semibold", "完了" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
