use bluer::Address;
use reedline::{Prompt};
use std::{sync::{Arc,RwLock},borrow::Cow};

pub struct ListedDevice{
    pub alias: String,
    pub addr: Address,
}
impl ListedDevice{
    pub  async  fn new(alias: String, addr: Address) -> Self{
        Self {
            alias,
            addr,
        }
    }
}

pub struct CustomPrompt{
    pub device_list: Arc<RwLock<Vec<ListedDevice>>>,
}

impl Prompt for CustomPrompt{
    fn render_prompt_left(&self) -> Cow<'_, str> {
        
        let devies = self.device_list.read().unwrap();

        let mut output = String::new();

        for device in devies.iter(){
            output.push_str(format!("Name: {},Address: {}\n", device.alias, device.addr).as_str());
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