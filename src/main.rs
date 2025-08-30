use bevy::prelude::*;
use bevy::window::WindowPlugin;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Selecting, // カード選択中
    Revealing, // 答え合わせ
}

#[derive(Resource, Debug, Clone)]
struct GameData {
    target: u8,
    cards: [u8; 4],
    phase: Phase,
}

#[derive(Component)]
struct Card {
    index: usize,
}

#[derive(Component)]
struct CardBack;

#[derive(Component)]
struct ResultText;

#[derive(Component)]
struct TargetText;

#[derive(Component)]
struct NextButton;

#[derive(Resource, Debug, Clone)]
struct Config {
    // レイアウト
    root_w_percent: f32,
    root_h_percent: f32,
    row_gap_px: f32,
    cards_gap_px: f32,
    // ターゲット表示
    target_font_size: f32,
    // カード
    card_w_px: f32,
    card_h_px: f32,
    card_text_font_size: f32,
    // 色
    root_bg: Color,
    card_back_color: Color,
    card_face_color: Color,
    target_text_color: Color,
    card_text_color: Color,
    result_good_color: Color,
    result_fail_color: Color,
    // Next ボタン
    next_button_font_size: f32,
    next_button_padding_px: f32,
    next_button_margin_px: f32,
    next_button_bg_color: Color,
    next_button_text_color: Color,
    // ルール
    target_min: u8,
    target_max: u8,
    card_min: u8,
    card_max: u8,
    card_count: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // レイアウト
            root_w_percent: 100.0,
            root_h_percent: 100.0,
            row_gap_px: 24.0,
            cards_gap_px: 16.0,
            // ターゲット表示
            target_font_size: 64.0,
            // カード
            card_w_px: 80.0,
            card_h_px: 120.0,
            card_text_font_size: 36.0,
            // 色
            root_bg: Color::srgb(0.96, 0.96, 0.96),
            card_back_color: Color::srgb(0.20, 0.35, 0.63),
            card_face_color: Color::srgb(0.90, 0.90, 0.90),
            target_text_color: Color::BLACK,
            card_text_color: Color::BLACK,
            result_good_color: Color::srgb(0.0, 0.6, 0.0),
            result_fail_color: Color::srgb(0.8, 0.0, 0.0),
            // Next ボタン
            next_button_font_size: 28.0,
            next_button_padding_px: 10.0,
            next_button_margin_px: 16.0,
            next_button_bg_color: Color::srgb(0.20, 0.20, 0.20),
            next_button_text_color: Color::WHITE,
            // ルール
            target_min: 1,
            target_max: 9,
            card_min: 0,
            card_max: 10,
            card_count: 4,
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "HighLow".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Config::default())
        .add_systems(Startup, (spawn_camera, setup_ui))
        .add_systems(Update, (handle_card_click, handle_next_click))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}

fn setup_ui(mut commands: Commands, config: Res<Config>) {
    // 問題データ（ターゲットとカード4枚）を生成し、リソースへ登録
    let mut rng = rand::thread_rng();
    let target: u8 = rng.gen_range(config.target_min..=config.target_max);
    let cards = [
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
    ];
    commands.insert_resource(GameData {
        target,
        cards,
        phase: Phase::Selecting,
    });

    // ルートノード（全体レイアウト）
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(config.root_w_percent),
                height: Val::Percent(config.root_h_percent),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(config.row_gap_px),
                ..default()
            },
            background_color: BackgroundColor(config.root_bg),
            ..default()
        })
        .with_children(|parent| {
            // 上段: ターゲット数字（1〜9からランダムで1つ）
            parent.spawn((
                TargetText,
                TextBundle::from_section(
                    format!("{}", target),
                    TextStyle {
                        font_size: config.target_font_size,
                        color: config.target_text_color,
                        ..default()
                    },
                ),
            ));

            // 下段: 裏向きカード
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(config.root_w_percent),
                        height: Val::Auto,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(config.cards_gap_px),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|row| {
                    for i in 0..config.card_count {
                        row.spawn((
                            ButtonBundle {
                                style: Style {
                                    width: Val::Px(config.card_w_px),
                                    height: Val::Px(config.card_h_px),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                background_color: BackgroundColor(config.card_back_color),
                                ..default()
                            },
                            CardBack,
                            Card { index: i },
                        ))
                        .with_children(|btn| {
                            btn.spawn(
                                TextBundle::from_section(
                                    "?",
                                    TextStyle {
                                        font_size: config.card_text_font_size,
                                        color: config.card_text_color,
                                        ..default()
                                    },
                                ),
                            );
                        });
                    }
                });

            // 結果表示（初期は空文字）
            parent.spawn((
                ResultText,
                TextBundle::from_section(
                    "",
                    TextStyle {
                        font_size: config.target_font_size,
                        color: config.target_text_color,
                        ..default()
                    },
                ),
            ));

            // Next ボタン（右下、初期は Hidden）
            parent
                .spawn((
                    NextButton,
                    ButtonBundle {
                        style: Style {
                            position_type: PositionType::Absolute,
                            right: Val::Px(config.next_button_margin_px),
                            bottom: Val::Px(config.next_button_margin_px),
                            padding: UiRect::all(Val::Px(config.next_button_padding_px)),
                            ..default()
                        },
                        background_color: BackgroundColor(config.next_button_bg_color),
                        visibility: Visibility::Hidden,
                        ..default()
                    },
                ))
                .with_children(|btn| {
                    btn.spawn(TextBundle::from_section(
                        "Next",
                        TextStyle {
                            font_size: config.next_button_font_size,
                            color: config.next_button_text_color,
                            ..default()
                        },
                    ));
                });
        });
}

fn handle_card_click(
    mut game: ResMut<GameData>,
    config: Res<Config>,
    interaction_q: Query<(Entity, &Interaction, &Card), (Changed<Interaction>, With<Card>)>,
    mut cards_q: Query<(Entity, &mut BackgroundColor, &Card)>,
    children_q: Query<&Children>,
    mut text_q: Query<&mut Text, (Without<ResultText>, Without<TargetText>)>,
    mut result_text_q: Query<&mut Text, With<ResultText>>,
    mut next_vis_q: Query<&mut Visibility, With<NextButton>>,
) {
    // 既に答え合わせ中なら無視
    if !matches!(game.phase, Phase::Selecting) {
        return;
    }

    // 押下されたカードを特定
    let mut pressed_index: Option<usize> = None;
    for (_entity, interaction, card) in &interaction_q {
        if *interaction == Interaction::Pressed {
            pressed_index = Some(card.index);
            break;
        }
    }
    let Some(pressed_index) = pressed_index else {
        return;
    };

    // 状態遷移
    game.phase = Phase::Revealing;

    // 全カードを表向きにし、数字を表示
    for (entity, mut bg, card) in &mut cards_q {
        // 見た目を明るくして表向き感を出す
        *bg = BackgroundColor(config.card_face_color);
        if let Ok(children) = children_q.get(entity) {
            for &child in children {
                if let Ok(mut text) = text_q.get_mut(child) {
                    if let Some(section) = text.sections.get_mut(0) {
                        section.value = format!("{}", game.cards[card.index]);
                    }
                }
            }
        }
    }

    // 正誤判定: 選んだカード > ターゲット なら GOOD、それ以外は FAIL
    let chosen_value = game.cards[pressed_index];
    let is_good = chosen_value > game.target;

    // 結果表示を更新
    if let Ok(mut text) = result_text_q.get_single_mut() {
        if let Some(section) = text.sections.get_mut(0) {
            section.value = if is_good { "GOOD".to_string() } else { "FAIL".to_string() };
            section.style.color = if is_good {
                config.result_good_color
            } else {
                config.result_fail_color
            };
        }
    }

    // Next ボタンを表示
    if let Ok(mut vis) = next_vis_q.get_single_mut() {
        *vis = Visibility::Visible;
    }
}

fn handle_next_click(
    mut game: ResMut<GameData>,
    config: Res<Config>,
    next_interaction_q: Query<&Interaction, (Changed<Interaction>, With<NextButton>)>,
    mut cards_q: Query<(Entity, &mut BackgroundColor, &Card)>,
    children_q: Query<&Children>,
    mut card_text_q: Query<&mut Text, (Without<ResultText>, Without<TargetText>)>,
    mut result_text_q: Query<&mut Text, (With<ResultText>, Without<TargetText>)>,
    mut target_text_q: Query<&mut Text, (With<TargetText>, Without<ResultText>)>,
    mut next_vis_q: Query<&mut Visibility, With<NextButton>>,
) {
    // 答え合わせ状態でのみ Next を処理
    if !matches!(game.phase, Phase::Revealing) {
        return;
    }

    // Next が押されたか？
    let mut pressed = false;
    for interaction in &next_interaction_q {
        if *interaction == Interaction::Pressed {
            pressed = true;
            break;
        }
    }
    if !pressed {
        return;
    }

    // 新しい問題を作成
    let mut rng = rand::thread_rng();
    game.target = rng.gen_range(config.target_min..=config.target_max);
    game.cards = [
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
        rng.gen_range(config.card_min..=config.card_max),
    ];

    // ターゲット表示を更新
    if let Ok(mut text) = target_text_q.get_single_mut() {
        if let Some(section) = text.sections.get_mut(0) {
            section.value = format!("{}", game.target);
        }
    }

    // 結果表示をクリア
    if let Ok(mut text) = result_text_q.get_single_mut() {
        if let Some(section) = text.sections.get_mut(0) {
            section.value.clear();
            section.style.color = config.target_text_color;
        }
    }

    // カードを裏に戻し、「?」にする
    for (entity, mut bg, _card) in &mut cards_q {
        *bg = BackgroundColor(config.card_back_color);
        if let Ok(children) = children_q.get(entity) {
            for &child in children {
                if let Ok(mut text) = card_text_q.get_mut(child) {
                    if let Some(section) = text.sections.get_mut(0) {
                        section.value = "?".to_string();
                    }
                }
            }
        }
    }

    // Next ボタンを隠し、状態を選択中へ
    if let Ok(mut vis) = next_vis_q.get_single_mut() {
        *vis = Visibility::Hidden;
    }
    game.phase = Phase::Selecting;
}
