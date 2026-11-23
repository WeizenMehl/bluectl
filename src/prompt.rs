use bluer::Device;
use reedline::{Prompt};
use std::{sync::{Arc,RwLock},borrow::Cow};

pub struct CustomPrompt{
    pub device_list: Arc<RwLock<Vec<Device>>>,
}

impl Prompt for CustomPrompt{
    fn render_prompt_left(&self) -> Cow<'_, str> {


        Cow::Borrowed("bluectl>")
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_indicator(&self, _prompt_mode: reedline::PromptEditMode) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_history_search_indicator(
        &self,
        history_search: reedline::PromptHistorySearch,
    ) -> Cow<'_, str>
    {
        Cow::Owned(format!("(reverse-search: {})",history_search.term
    ))
    }

}