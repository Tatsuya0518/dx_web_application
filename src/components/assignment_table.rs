use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;

/// 担当調整表コンポーネント
#[component]
pub fn AssignmentTable(user_id_prop: String) -> Element {
    let user_id = use_signal(|| user_id_prop.clone());
    let mut assignments = use_signal(|| Vec::<Assignment>::new());
    let mut show_form = use_signal(|| false);
    let mut task_name = use_signal(|| String::new());
    let mut description = use_signal(|| String::new());
    let mut start_date = use_signal(|| chrono::Utc::now().naive_utc().date().to_string());
    let mut priority = use_signal(|| 1);

    // 初回ロード
    use_effect({
        move || {
            let user_id_val = user_id();
            spawn(async move {
                if let Ok(data) = get_assignments_by_user(user_id_val).await {
                    assignments.set(data);
                }
            });
        }
    });

    rsx! {
        div { class: "container mx-auto p-6",
            div { class: "flex justify-between items-center mb-6",
                h1 { class: "text-3xl font-bold", "担当調整表" }
                button {
                    class: "bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded",
                    onclick: move |_| show_form.set(!show_form()),
                    if show_form() {
                        "キャンセル"
                    } else {
                        "新規作成"
                    }
                }
            }

            // 新規作成フォーム
            if show_form() {
                div { class: "bg-white shadow-md rounded px-8 pt-6 pb-8 mb-6",
                    h2 { class: "text-xl font-bold mb-4", "新しいタスクを作成" }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2", "タスク名" }
                        input {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            r#type: "text",
                            value: "{task_name}",
                            oninput: move |evt| task_name.set(evt.value()),
                            placeholder: "タスク名を入力",
                        }
                    }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2", "説明" }
                        textarea {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            value: "{description}",
                            oninput: move |evt| description.set(evt.value()),
                            placeholder: "タスクの説明を入力",
                        }
                    }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2", "開始日" }
                        input {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            r#type: "date",
                            value: "{start_date}",
                            oninput: move |evt| start_date.set(evt.value()),
                        }
                    }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2", "優先度 (1-5)" }
                        input {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            r#type: "number",
                            min: "1",
                            max: "5",
                            value: "{priority}",
                            oninput: move |evt| {
                                if let Ok(val) = evt.value().parse::<i32>() {
                                    priority.set(val);
                                }
                            },
                        }
                    }

                    button {
                        class: "bg-green-500 hover:bg-green-700 text-white font-bold py-2 px-4 rounded",
                        onclick: move |_| {
                            let user_id_val = user_id();
                            let task_name_val = task_name();
                            let description_val = description();
                            let start_date_val = start_date();
                            let priority_val = priority();
                            spawn(async move {
                                if let Ok(date) = chrono::NaiveDate::parse_from_str(
                                    &start_date_val,
                                    "%Y-%m-%d",
                                ) {
                                    let data = CreateAssignment {
                                        user_id: user_id_val.clone(),
                                        task_name: task_name_val,
                                        description: description_val,
                                        start_date: date,
                                        priority: priority_val,
                                    };
                                    if let Ok(_) = create_assignment(data).await {
                                        if let Ok(data) = get_assignments_by_user(user_id_val).await {
                                            assignments.set(data);
                                        }
                                        show_form.set(false);
                                        task_name.set(String::new());
                                        description.set(String::new());
                                    }
                                }
                            });
                        },
                        "作成"
                    }
                }
            }

            // 担当一覧テーブル
            div { class: "bg-white shadow-md rounded overflow-hidden",
                table { class: "min-w-full",
                    thead { class: "bg-gray-200",
                        tr {
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "タスク名"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "説明"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "ステータス"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "開始日"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "優先度"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "アクション"
                            }
                        }
                    }
                    tbody { class: "bg-white divide-y divide-gray-200",
                        for assignment in assignments() {
                            tr { key: "{assignment.id}",
                                td { class: "px-6 py-4 whitespace-nowrap", "{assignment.task_name}" }
                                td { class: "px-6 py-4", "{assignment.description}" }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    span {
                                        class: match assignment.status.as_str() {
                                            "Completed" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-green-100 text-green-800"
                                            }
                                            "Assigned" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-blue-100 text-blue-800"
                                            }
                                            "Pending" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-yellow-100 text-yellow-800"
                                            }
                                            _ => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-gray-100 text-gray-800"
                                            }
                                        },
                                        "{assignment.status}"
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap", "{assignment.start_date}" }
                                td { class: "px-6 py-4 whitespace-nowrap", "{assignment.priority}" }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    select {
                                        class: "border rounded px-2 py-1",
                                        value: "{assignment.status}",
                                        onchange: move |evt| {
                                            let id = assignment.id.clone();
                                            let status = evt.value();
                                            let user_id_val = user_id();
                                            spawn(async move {
                                                if let Ok(_) = update_assignment_status(id, status).await {
                                                    if let Ok(data) = get_assignments_by_user(user_id_val).await {
                                                        assignments.set(data);
                                                    }
                                                }
                                            });
                                        },
                                        option { value: "Assigned", "担当中" }
                                        option { value: "Pending", "保留" }
                                        option { value: "Completed", "完了" }
                                        option { value: "Cancelled", "キャンセル" }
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
