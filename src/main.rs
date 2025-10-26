use dioxus::prelude::*;

mod models;
mod components;

#[cfg(feature = "server")]
mod server;

use components::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/assignments")]
    Assignments {},
    #[route("/attendance")]
    Attendance {},
    #[route("/calendar")]
    CalendarView {},
    #[route("/worklog")]
    WorkLog {},
    #[route("/status")]
    Status {},
    #[route("/skillmap")]
    SkillMapView {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
    // データベース初期化
    if let Err(e) = server::init_db().await {
        eprintln!("Failed to initialize database: {}", e);
        return;
    }

    dioxus::launch(App);
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}


/// Home page
#[component]
fn Home() -> Element {
    rsx! {
        div { class: "container mx-auto p-6",
            h1 { class: "text-4xl font-bold mb-6 text-center", "業務管理システム" }

            div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6",
                // 担当調整表
                Link {
                    to: Route::Assignments {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "📋" }
                    h2 { class: "text-xl font-bold mb-2", "担当調整表" }
                    p { class: "text-gray-600", "タスクの担当者と期限を管理します" }
                }

                // 出勤表
                Link {
                    to: Route::Attendance {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "🕐" }
                    h2 { class: "text-xl font-bold mb-2", "出勤表" }
                    p { class: "text-gray-600", "出勤状況と勤務時間を記録します" }
                }

                // カレンダー
                Link {
                    to: Route::CalendarView {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "📅" }
                    h2 { class: "text-xl font-bold mb-2", "カレンダー" }
                    p { class: "text-gray-600",
                        "担当と出勤を統合したカレンダービュー"
                    }
                }

                // 工数管理
                Link {
                    to: Route::WorkLog {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "⏱️" }
                    h2 { class: "text-xl font-bold mb-2", "工数管理" }
                    p { class: "text-gray-600", "タスクの工数を記録・管理します" }
                }

                // ステータス確認
                Link {
                    to: Route::Status {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "👥" }
                    h2 { class: "text-xl font-bold mb-2", "ステータス確認" }
                    p { class: "text-gray-600", "メンバーの作業状況を確認します" }
                }

                // スキルマップ
                Link {
                    to: Route::SkillMapView {},
                    class: "block p-6 bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow",
                    div { class: "text-2xl mb-2", "📊" }
                    h2 { class: "text-xl font-bold mb-2", "スキルマップ" }
                    p { class: "text-gray-600", "チームのスキル状況を可視化します" }
                }
            }
        }
    }
}

// ページコンポーネント
#[component]
fn Assignments() -> Element {
    // デモ用のユーザーID（実際はログイン機能で取得）
    let user_id = "demo-user-1".to_string();
    rsx! {
        AssignmentTable { user_id_prop: user_id }
    }
}

#[component]
fn Attendance() -> Element {
    let user_id = "demo-user-1".to_string();
    rsx! {
        AttendanceTable { user_id_prop: user_id }
    }
}

#[component]
fn CalendarView() -> Element {
    let user_id = "demo-user-1".to_string();
    rsx! {
        Calendar { user_id_prop: user_id }
    }
}

#[component]
fn WorkLog() -> Element {
    let user_id = "demo-user-1".to_string();
    rsx! {
        WorkLogForm { user_id_prop: user_id }
    }
}

#[component]
fn Status() -> Element {
    rsx! {
        StatusDashboard {}
    }
}

#[component]
fn SkillMapView() -> Element {
    rsx! {
        SkillMap {}
    }
}

/// Shared navbar component.
#[component]
fn Navbar() -> Element {
    rsx! {
        nav { class: "bg-gray-800 text-white shadow-lg",
            div { class: "container mx-auto px-4",
                div { class: "flex items-center justify-between h-16",
                    Link {
                        to: Route::Home {},
                        class: "text-xl font-bold hover:text-gray-300",
                        "業務管理"
                    }

                    div { class: "flex space-x-4",
                        Link {
                            to: Route::Assignments {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "担当調整"
                        }
                        Link {
                            to: Route::Attendance {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "出勤表"
                        }
                        Link {
                            to: Route::CalendarView {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "カレンダー"
                        }
                        Link {
                            to: Route::WorkLog {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "工数管理"
                        }
                        Link {
                            to: Route::Status {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "ステータス"
                        }
                        Link {
                            to: Route::SkillMapView {},
                            class: "hover:bg-gray-700 px-3 py-2 rounded",
                            "スキルマップ"
                        }
                    }
                }
            }
        }

        div { class: "min-h-screen bg-gray-100", Outlet::<Route> {} }
    }
}

