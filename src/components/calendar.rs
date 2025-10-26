use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;
use chrono::Datelike;

/// カレンダーコンポーネント（担当調整表と出勤表のデータを統合）
#[component]
pub fn Calendar(user_id_prop: String) -> Element {
    let user_id = use_signal(|| user_id_prop.clone());
    let mut year = use_signal(|| chrono::Utc::now().year());
    let mut month = use_signal(|| chrono::Utc::now().month());
    let mut assignments = use_signal(|| Vec::<Assignment>::new());
    let mut attendance = use_signal(|| Vec::<Attendance>::new());
    let mut hover_date = use_signal(|| None::<chrono::NaiveDate>);

    // データをロード
    let load_data = move || {
        let user_id_val = user_id();
        let y = year();
        let m = month();

        spawn(async move {
            // 担当調整表を取得
            if let Ok(data) = get_assignments_by_user(user_id_val.clone()).await {
                assignments.set(data);
            }

            // 出勤表を取得
            if let Ok(data) = get_attendance(user_id_val, y, m).await {
                attendance.set(data);
            }
        });
    };

    // 初回ロード
    use_effect({
        move || {
            load_data();
        }
    });

    // カレンダーの日付リストを生成
    let get_calendar_days = move || -> Vec<Option<u32>> {
        let first_day = chrono::NaiveDate::from_ymd_opt(year(), month(), 1).unwrap();
        let days_in_month = if month() == 12 {
            chrono::NaiveDate::from_ymd_opt(year() + 1, 1, 1).unwrap()
        } else {
            chrono::NaiveDate::from_ymd_opt(year(), month() + 1, 1).unwrap()
        }
        .signed_duration_since(first_day)
        .num_days() as u32;

        let first_weekday = first_day.weekday().num_days_from_monday() as usize;

        let mut days = vec![None; first_weekday];
        for day in 1..=days_in_month {
            days.push(Some(day));
        }

        days
    };

    // 特定の日付のデータを取得
    let get_day_info = move |day: u32| -> (Vec<Assignment>, Option<Attendance>) {
        let date = chrono::NaiveDate::from_ymd_opt(year(), month(), day).unwrap();

        let day_assignments: Vec<Assignment> = assignments()
            .into_iter()
            .filter(|a| {
                a.start_date <= date && (a.end_date.is_none() || a.end_date.unwrap() >= date)
            })
            .collect();

        let day_attendance = attendance()
            .into_iter()
            .find(|a| a.date == date);

        (day_assignments, day_attendance)
    };

    rsx! {
        div { class: "container mx-auto p-6",
            div { class: "flex justify-between items-center mb-6",
                h1 { class: "text-3xl font-bold", "カレンダー" }

                div { class: "flex gap-4 items-center",
                    button {
                        class: "bg-gray-300 hover:bg-gray-400 text-gray-800 font-bold py-2 px-4 rounded-l",
                        onclick: move |_| {
                            if month() == 1 {
                                year.set(year() - 1);
                                month.set(12);
                            } else {
                                month.set(month() - 1);
                            }
                            load_data();
                        },
                        "前月"
                    }

                    div { class: "text-xl font-bold", "{year()}年 {month()}月" }

                    button {
                        class: "bg-gray-300 hover:bg-gray-400 text-gray-800 font-bold py-2 px-4 rounded-r",
                        onclick: move |_| {
                            if month() == 12 {
                                year.set(year() + 1);
                                month.set(1);
                            } else {
                                month.set(month() + 1);
                            }
                            load_data();
                        },
                        "次月"
                    }
                }
            }

            // カレンダーグリッド
            div { class: "bg-white shadow-md rounded overflow-hidden",
                // 曜日ヘッダー
                div { class: "grid grid-cols-7 bg-gray-200",
                    for day in ["月", "火", "水", "木", "金", "土", "日"] {
                        div { class: "p-2 text-center font-bold text-sm", "{day}" }
                    }
                }

                // カレンダー本体
                div { class: "grid grid-cols-7",
                    for (index , day_opt) in get_calendar_days().into_iter().enumerate() {
                        if let Some(day) = day_opt {
                            {
                                let (day_assignments, day_attendance) = get_day_info(day);
                                let date = chrono::NaiveDate::from_ymd_opt(year(), month(), day).unwrap();
                                let is_today = date == chrono::Utc::now().naive_utc().date();
                                rsx! {
                                    div {
                                        key: "{index}",
                                        class: if is_today { "border p-2 min-h-24 hover:bg-gray-50 relative bg-blue-50" } else { "border p-2 min-h-24 hover:bg-gray-50 relative" },
                                        onmouseenter: move |_| hover_date.set(Some(date)),
                                        onmouseleave: move |_| hover_date.set(None),
                                    
                                        // 日付
                                        div { class: "font-bold text-sm mb-1", "{day}" }
                                    
                                        // 出勤情報
                                        {day_attendance.clone().map(|att| rsx! {
                                            div { class: "text-xs mb-1",
                                                span {
                                                    class: match att.attendance_type.as_str() {
                                                        "Present" => "px-1 py-0.5 rounded bg-green-200 text-green-800",
                                                        "Remote" => "px-1 py-0.5 rounded bg-blue-200 text-blue-800",
                                                        "Holiday" => "px-1 py-0.5 rounded bg-purple-200 text-purple-800",
                                                        "Absent" => "px-1 py-0.5 rounded bg-red-200 text-red-800",
                                                        "HalfDay" => "px-1 py-0.5 rounded bg-yellow-200 text-yellow-800",
                                                        _ => "px-1 py-0.5 rounded bg-gray-200 text-gray-800",
                                                    },
                                                    match att.attendance_type.as_str() {
                                                        "Present" => "出勤",
                                                        "Remote" => "リモート",
                                                        "Holiday" => "休暇",
                                                        "Absent" => "欠勤",
                                                        "HalfDay" => "半休",
                                                        _ => &att.attendance_type,
                                                    }
                                                }
                                            }
                                        })}
                                    
                                        // 担当タスク（最大2件表示）
                                        for (i , assignment) in day_assignments.iter().take(2).enumerate() {
                                            div { key: "{i}", class: "text-xs mb-1 truncate",
                                                span {
                                                    class: match assignment.status.as_str() {
                                                        "Completed" => "px-1 py-0.5 rounded bg-green-100 text-green-700",
                                                        "Assigned" => "px-1 py-0.5 rounded bg-blue-100 text-blue-700",
                                                        "Pending" => "px-1 py-0.5 rounded bg-yellow-100 text-yellow-700",
                                                        _ => "px-1 py-0.5 rounded bg-gray-100 text-gray-700",
                                                    },
                                                    "{assignment.task_name}"
                                                }
                                            }
                                        }
                                    
                                        if day_assignments.len() > 2 {
                                            div { class: "text-xs text-gray-500", "+{day_assignments.len() - 2}件" }
                                        }
                                    
                                        // ホバー時の詳細表示
                                        if hover_date() == Some(date)
                                            && (!day_assignments.is_empty() || day_attendance.is_some())
                                        {
                                            div {
                                                class: "absolute z-10 bg-white border-2 border-gray-300 rounded shadow-lg p-4 min-w-64 left-0 top-full mt-1",
                                                style: "max-height: 300px; overflow-y: auto;",
                                    
                                                div { class: "font-bold mb-2", "{year()}年{month()}月{day}日" }
                                    
                                                // 出勤詳細
                                                {
                                                    day_attendance
                                                        .clone()
                                                        .map(|att| {
                                                            let att_type_text = match att.attendance_type.as_str() {
                                                                "Present" => "出勤",
                                                                "Remote" => "リモート",
                                                                "Holiday" => "休暇",
                                                                "Absent" => "欠勤",
                                                                "HalfDay" => "半休",
                                                                _ => &att.attendance_type,
                                                            };
                                                            rsx! {
                                                                div { class: "mb-3 pb-3 border-b",
                                                                    div { class: "font-semibold text-sm mb-1", "出勤情報" }
                                                                    div { class: "text-sm", "タイプ: {att_type_text}" }
                                                                    {att.check_in.map(|check_in| rsx! {
                                                                        div { class: "text-sm", "出勤: {check_in}" }
                                                                    })}
                                                                    {att.check_out.map(|check_out| rsx! {
                                                                        div { class: "text-sm", "退勤: {check_out}" }
                                                                    })}
                                                                    {att.notes.as_ref().map(|notes| rsx! {
                                                                        div { class: "text-sm text-gray-600", "備考: {notes}" }
                                                                    })}
                                                                }
                                                            }
                                                        })
                                                }
                                    
                                                // 担当タスク詳細
                                                if !day_assignments.is_empty() {
                                                    div {
                                                        div { class: "font-semibold text-sm mb-1", "担当タスク" }
                                                        for assignment in day_assignments.iter() {
                                                            div { class: "mb-2 text-sm",
                                                                div { class: "font-medium", "{assignment.task_name}" }
                                                                div { class: "text-gray-600", "{assignment.description}" }
                                                                div {
                                                                    span {
                                                                        class: match assignment.status.as_str() {
                                                                            "Completed" => "px-2 py-1 rounded text-xs bg-green-100 text-green-700",
                                                                            "Assigned" => "px-2 py-1 rounded text-xs bg-blue-100 text-blue-700",
                                                                            "Pending" => "px-2 py-1 rounded text-xs bg-yellow-100 text-yellow-700",
                                                                            _ => "px-2 py-1 rounded text-xs bg-gray-100 text-gray-700",
                                                                        },
                                                                        "{assignment.status}"
                                                                    }
                                                                    span { class: "ml-2 text-xs text-gray-500",
                                                                        "優先度: {assignment.priority}"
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
                            }
                        } else {
                            div {
                                key: "{index}",
                                class: "border p-2 min-h-24 bg-gray-50",
                            }
                        }
                    }
                }
            }
        }
    }
}
