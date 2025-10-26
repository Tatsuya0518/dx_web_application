use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;
use chrono::Datelike;

/// 出勤表コンポーネント
#[component]
pub fn AttendanceTable(user_id_prop: String) -> Element {
    let user_id = use_signal(|| user_id_prop.clone());
    let mut attendance_list = use_signal(|| Vec::<Attendance>::new());
    let mut year = use_signal(|| chrono::Utc::now().year());
    let mut month = use_signal(|| chrono::Utc::now().month());
    let mut show_form = use_signal(|| false);
    let mut selected_date = use_signal(|| chrono::Utc::now().naive_utc().date().to_string());
    let mut attendance_type = use_signal(|| "Present".to_string());
    let mut check_in = use_signal(|| "09:00".to_string());
    let mut check_out = use_signal(|| "18:00".to_string());
    let mut notes = use_signal(|| String::new());

    // 出勤データをロード
    let load_attendance = move || {
        let user_id_val = user_id();
        let y = year();
        let m = month();
        spawn(async move {
            if let Ok(data) = get_attendance(user_id_val, y, m).await {
                attendance_list.set(data);
            }
        });
    };

    // 初回ロード
    use_effect({
        move || {
            load_attendance();
        }
    });

    rsx! {
        div { class: "container mx-auto p-6",
            div { class: "flex justify-between items-center mb-6",
                h1 { class: "text-3xl font-bold", "出勤表" }

                div { class: "flex gap-4 items-center",
                    // 年月選択
                    select {
                        class: "border rounded px-3 py-2",
                        value: "{year}",
                        onchange: move |evt| {
                            if let Ok(val) = evt.value().parse::<i32>() {
                                year.set(val);
                                load_attendance();
                            }
                        },
                        for y in (2020..=2030) {
                            option { value: "{y}", "{y}年" }
                        }
                    }

                    select {
                        class: "border rounded px-3 py-2",
                        value: "{month}",
                        onchange: move |evt| {
                            if let Ok(val) = evt.value().parse::<u32>() {
                                month.set(val);
                                load_attendance();
                            }
                        },
                        for m in 1..=12 {
                            option { value: "{m}", "{m}月" }
                        }
                    }

                    button {
                        class: "bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded",
                        onclick: move |_| show_form.set(!show_form()),
                        if show_form() {
                            "キャンセル"
                        } else {
                            "新規登録"
                        }
                    }
                }
            }

            // 新規登録フォーム
            if show_form() {
                div { class: "bg-white shadow-md rounded px-8 pt-6 pb-8 mb-6",
                    h2 { class: "text-xl font-bold mb-4", "出勤記録を登録" }

                    div { class: "grid grid-cols-2 gap-4",
                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "日付"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "date",
                                value: "{selected_date}",
                                oninput: move |evt| selected_date.set(evt.value()),
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "出勤タイプ"
                            }
                            select {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                value: "{attendance_type}",
                                onchange: move |evt| attendance_type.set(evt.value()),
                                option { value: "Present", "出勤" }
                                option { value: "Remote", "リモート" }
                                option { value: "Holiday", "休暇" }
                                option { value: "Absent", "欠勤" }
                                option { value: "HalfDay", "半休" }
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "出勤時刻"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "time",
                                value: "{check_in}",
                                oninput: move |evt| check_in.set(evt.value()),
                            }
                        }

                        div { class: "mb-4",
                            label { class: "block text-gray-700 text-sm font-bold mb-2",
                                "退勤時刻"
                            }
                            input {
                                class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                                r#type: "time",
                                value: "{check_out}",
                                oninput: move |evt| check_out.set(evt.value()),
                            }
                        }
                    }

                    div { class: "mb-4",
                        label { class: "block text-gray-700 text-sm font-bold mb-2", "備考" }
                        textarea {
                            class: "shadow appearance-none border rounded w-full py-2 px-3 text-gray-700",
                            value: "{notes}",
                            oninput: move |evt| notes.set(evt.value()),
                            placeholder: "備考を入力",
                        }
                    }

                    button {
                        class: "bg-green-500 hover:bg-green-700 text-white font-bold py-2 px-4 rounded",
                        onclick: move |_| {
                            let user_id_val = user_id();
                            let date_str = selected_date();
                            let att_type = attendance_type();
                            let check_in_str = check_in();
                            let check_out_str = check_out();
                            let notes_str = Some(notes()).filter(|n| !n.is_empty());
                            spawn(async move {
                                if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                                    let check_in_time = chrono::NaiveTime::parse_from_str(
                                            &check_in_str,
                                            "%H:%M",
                                        )
                                        .ok();
                                    let check_out_time = chrono::NaiveTime::parse_from_str(
                                            &check_out_str,
                                            "%H:%M",
                                        )
                                        .ok();
                                    let att_type_enum = match att_type.as_str() {
                                        "Present" => AttendanceType::Present,
                                        "Remote" => AttendanceType::Remote,
                                        "Holiday" => AttendanceType::Holiday,
                                        "Absent" => AttendanceType::Absent,
                                        "HalfDay" => AttendanceType::HalfDay,
                                        _ => AttendanceType::Present,
                                    };
                                    let data = CreateAttendance {
                                        user_id: user_id_val,
                                        date,
                                        attendance_type: att_type_enum,
                                        check_in: check_in_time,
                                        check_out: check_out_time,
                                        notes: notes_str,
                                    };
                                    if let Ok(_) = create_attendance(data).await {
                                        show_form.set(false);
                                        load_attendance();
                                    }
                                }
                            });
                        },
                        "登録"
                    }
                }
            }

            // 出勤一覧テーブル
            div { class: "bg-white shadow-md rounded overflow-hidden",
                table { class: "min-w-full",
                    thead { class: "bg-gray-200",
                        tr {
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "日付"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "出勤タイプ"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "出勤"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "退勤"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "勤務時間"
                            }
                            th { class: "px-6 py-3 text-left text-xs font-medium text-gray-700 uppercase tracking-wider",
                                "備考"
                            }
                        }
                    }
                    tbody { class: "bg-white divide-y divide-gray-200",
                        for att in attendance_list() {
                            tr { key: "{att.id}",
                                td { class: "px-6 py-4 whitespace-nowrap", "{att.date}" }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    span {
                                        class: match att.attendance_type.as_str() {
                                            "Present" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-green-100 text-green-800"
                                            }
                                            "Remote" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-blue-100 text-blue-800"
                                            }
                                            "Holiday" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-purple-100 text-purple-800"
                                            }
                                            "Absent" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-red-100 text-red-800"
                                            }
                                            "HalfDay" => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-yellow-100 text-yellow-800"
                                            }
                                            _ => {
                                                "px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-gray-100 text-gray-800"
                                            }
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
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    if let Some(check_in) = att.check_in {
                                        "{check_in}"
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    if let Some(check_out) = att.check_out {
                                        "{check_out}"
                                    }
                                }
                                td { class: "px-6 py-4 whitespace-nowrap",
                                    if let Some(hours) = att.calculate_work_hours() {
                                        "{hours / 60}時間{hours % 60}分"
                                    }
                                }
                                td { class: "px-6 py-4",
                                    if let Some(notes) = &att.notes {
                                        "{notes}"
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
