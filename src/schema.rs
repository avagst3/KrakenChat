// @generated automatically by Diesel CLI.

diesel::table! {
    channels (id) {
        id -> Text,
        name -> Text,
    }
}

diesel::table! {
    user_channels (user_id, channel_id) {
        user_id -> Text,
        channel_id -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Text,
        name -> Text,
        password -> Text,
        picture_path -> Text,
    }
}

diesel::joinable!(user_channels -> channels (channel_id));
diesel::joinable!(user_channels -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    channels,
    user_channels,
    users,
);
