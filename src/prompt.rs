use bluectl::{FilterMode, ListedDevice};
use reedline::{Prompt};
use std::{sync::{Arc,RwLock},borrow::Cow};
use tokio::sync::watch;

pub struct CustomPrompt{
    pub device_list: Arc<RwLock<Vec<ListedDevice>>>,
    pub mode: watch::Receiver<FilterMode>,
}

impl Prompt for CustomPrompt{
    fn render_prompt_left(&self) -> Cow<'_, str> {

        let devices = self.device_list.read().unwrap();
        let mode = *self.mode.borrow();

        let mut output = String::new();

        for device in devices.iter().filter(|d| mode.matches(d)){
            output.push_str(&format!("Name: {},Address: {}\n", device.alias, device.addr));
        }

        Cow::Owned(output)
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_indicator(&self, _prompt_mode: reedline::PromptEditMode) -> Cow<'_, str> {
        Cow::Borrowed("bluectl>")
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