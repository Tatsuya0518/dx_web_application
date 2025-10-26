use dioxus::prelude::*;
use crate::models::*;
use crate::server::*;

/// レベルバーコンポーネント
#[component]
fn LevelBar(level: usize, count: usize, max_count: usize) -> Element {
    let height_percent = if max_count > 0 {
        (count as f64 / max_count as f64) * 100.0
    } else {
        0.0
    };

    rsx! {
        div {
            class: "flex-1 flex flex-col items-center",
            div {
                class: "w-full bg-blue-500 rounded-t transition-all hover:bg-blue-600",
                style: "height: {height_percent}%",
                title: "{count}人"
            }
            div { class: "text-xs mt-1", "Lv{level}" }
            div { class: "text-xs text-gray-600", "{count}" }
        }
    }
}

/// スキルマップコンポーネント
#[component]
pub fn SkillMap() -> Element {
    let mut skill_map_data = use_signal(|| Vec::<SkillMapData>::new());
    let mut filter_category = use_signal(|| "全て".to_string());

    // データをロード
    use_effect(move || {
        spawn(async move {
            if let Ok(data) = get_skill_map().await {
                skill_map_data.set(data);
            }
        });
    });

    // カテゴリ一覧を取得
    let get_categories = move || -> Vec<String> {
        let mut categories: Vec<String> = skill_map_data()
            .iter()
            .map(|s| s.skill_category.clone())
            .collect();
        categories.sort();
        categories.dedup();
        categories
    };

    // フィルタリングされたスキルマップ
    let filtered_skills = move || -> Vec<SkillMapData> {
        let category = filter_category();
        if category == "全て" {
            skill_map_data()
        } else {
            skill_map_data()
                .into_iter()
                .filter(|s| s.skill_category == category)
                .collect()
        }
    };

    rsx! {
        div { class: "container mx-auto p-6",
            div { class: "flex justify-between items-center mb-6",
                h1 { class: "text-3xl font-bold", "スキルマップ" }

                div {
                    label { class: "mr-2 text-gray-700 font-semibold", "カテゴリ:" }
                    select {
                        class: "border rounded px-3 py-2",
                        value: "{filter_category()}",
                        onchange: move |evt| filter_category.set(evt.value()),
                        option { value: "全て", "全て" }
                        for category in get_categories() {
                            option { value: "{category}", "{category}" }
                        }
                    }
                }
            }

            // スキルマップグリッド
            div { class: "grid gap-6",
                for skill_data in filtered_skills() {
                    div {
                        key: "{skill_data.skill_name}",
                        class: "bg-white shadow-md rounded-lg overflow-hidden",

                        // スキルヘッダー
                        div { class: "bg-gradient-to-r from-blue-500 to-purple-500 p-4 text-white",
                            div { class: "flex justify-between items-center",
                                div {
                                    h2 { class: "text-xl font-bold", "{skill_data.skill_name}" }
                                    div { class: "text-sm opacity-90", "{skill_data.skill_category}" }
                                }
                                div { class: "text-right",
                                    div { class: "text-2xl font-bold", "{skill_data.average_level:.1}" }
                                    div { class: "text-xs opacity-90", "平均レベル" }
                                }
                            }
                        }

                        // スキル詳細
                        div { class: "p-4",
                            div { class: "mb-4 text-sm text-gray-600",
                                "評価人数: {skill_data.user_count}人"
                            }

                            // レベル分布グラフ
                            div { class: "mb-4",
                                div { class: "text-sm font-semibold mb-2", "レベル分布" }
                                {
                                    let mut level_counts = vec![0; 6]; // 0-5
                                    for user_skill in &skill_data.users {
                                        if user_skill.level >= 0 && user_skill.level <= 5 {
                                            level_counts[user_skill.level as usize] += 1;
                                        }
                                    }
                                    let max_count = *level_counts.iter().max().unwrap_or(&1);

                                    rsx! {
                                        div { class: "flex items-end gap-2 h-32",
                                            for (level, count) in level_counts.iter().enumerate().skip(1) {
                                                LevelBar {
                                                    key: "{level}",
                                                    level: level,
                                                    count: *count,
                                                    max_count: max_count
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // ユーザー別スキルレベル
                            div {
                                div { class: "text-sm font-semibold mb-3", "ユーザー別評価" }
                                div { class: "space-y-3",
                                    for user_skill in skill_data.users.iter() {
                                        div {
                                            key: "{user_skill.user_id}",
                                            class: "border-l-4 border-blue-500 pl-3 py-2",

                                            div { class: "flex justify-between items-center mb-2",
                                                div { class: "font-medium", "{user_skill.user_name}" }
                                                div { class: "flex items-center gap-2",
                                                    // レベル表示（星）
                                                    div { class: "flex gap-1",
                                                        for i in 1..=5 {
                                                            span {
                                                                class: if i <= user_skill.level {
                                                                    "text-yellow-400"
                                                                } else {
                                                                    "text-gray-300"
                                                                },
                                                                "★"
                                                            }
                                                        }
                                                    }
                                                    span { class: "text-sm font-bold", "Lv {user_skill.level}" }
                                                }
                                            }

                                            // 達成率バー
                                            div {
                                                div { class: "flex justify-between text-xs text-gray-600 mb-1",
                                                    span { "平均からの達成率" }
                                                    span {
                                                        class: if user_skill.achievement_rate >= 100.0 {
                                                            "font-semibold text-green-600"
                                                        } else if user_skill.achievement_rate >= 80.0 {
                                                            "font-semibold text-blue-600"
                                                        } else {
                                                            "font-semibold text-orange-600"
                                                        },
                                                        "{user_skill.achievement_rate:.0}%"
                                                    }
                                                }
                                                div { class: "w-full bg-gray-200 rounded-full h-2.5",
                                                    div {
                                                        class: if user_skill.achievement_rate >= 100.0 {
                                                            "bg-green-600 h-2.5 rounded-full transition-all"
                                                        } else if user_skill.achievement_rate >= 80.0 {
                                                            "bg-blue-600 h-2.5 rounded-full transition-all"
                                                        } else {
                                                            "bg-orange-500 h-2.5 rounded-full transition-all"
                                                        },
                                                        style: "width: {if user_skill.achievement_rate > 150.0 { 100.0 } else { user_skill.achievement_rate.min(100.0) }}%"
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

            // スキルマップが空の場合
            if filtered_skills().is_empty() {
                div { class: "bg-white shadow-md rounded p-8 text-center text-gray-500",
                    div { class: "text-lg mb-2", "スキル評価データがありません" }
                    div { class: "text-sm", "スキル評価を登録してください" }
                }
            }
        }
    }
}
