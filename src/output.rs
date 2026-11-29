use std::sync::{Arc,RwLock};
use anyhow::Result;
use bluectl::{AdapterStatus, DeviceActionResult, SetAdapterResult, ToggleAdapterState};
use bluer::{AdapterEvent, Device, Adapter};
use futures::{Stream, StreamExt, pin_mut};
use reedline::RepaintSignal;
use tokio::sync::{oneshot::Receiver};

use crate::prompt::ListedDevice;

pub fn print_status(adapters_states: &Vec<AdapterStatus>)-> Result<()>{
    for state in adapters_states{
        println!("Name: {}", state.adapter_name);
        println!("\tAlias: {}", state.adapter_alias);
        println!("\tAddress: {}", state.adapter_address);
        println!("\tPowered: {}", state.powered);
        println!("\tDiscoverable: {}", state.discoverable);
        println!("\tPairable: {}", state.pairable);
    }
    Ok(())
}

pub async fn print_discovery_stream(discovery_stream:impl Stream<Item = AdapterEvent>, adapter:&Adapter) -> Result<()>{
    pin_mut!(discovery_stream);
    loop{
        if let Some(evt) = discovery_stream.next().await{
            print_stream(evt,adapter).await?;
        }
    }
}

pub async fn print_stream(evt: AdapterEvent,adapter:&Adapter) -> Result<()>{
    match evt{
        AdapterEvent::DeviceAdded(addr) => {
            let device = adapter.device(addr)?;
            println!("Added device:\n\tName:{}\n\tAddress{}",device.alias().await?,addr);
        }
        AdapterEvent::DeviceRemoved(addr) => {
            let device = adapter.device(addr)?;
            println!("Removed device:\n\tName:{}\n\tAddress{}",device.alias().await?,addr);
        }
        AdapterEvent::PropertyChanged(property) => {
            println!("{:?}",property);
        }
    }
    Ok(())
}

pub async fn discovery_status(discovery_stream:impl Stream<Item = AdapterEvent>, adapter:&Adapter,mut rx:Receiver<bool>, devices: Arc<RwLock<Vec<ListedDevice>>>, mode_thread: Arc<RwLock<Option<String>>> , repaint: RepaintSignal) -> Result<()>{
    pin_mut!(discovery_stream);
    let mut mode_temp = Some(String::new());
    loop{
        tokio::select! {
            Some(evt) = discovery_stream.next() =>{
                match evt{
                    AdapterEvent::DeviceAdded(addr) => {
                        let device = adapter.device(addr)?;
                        let alias = device.alias().await?;
                        let addr = device.address();

                        let listed_device = ListedDevice::new(alias, addr).await;

                        {
                            let mut devices_list = devices.write().unwrap();
                            let mode = mode_thread.read().unwrap().clone();
                            match mode{
                                Some(mode) =>{
                                    if mode == "all"{
                                        devices_list.push(listed_device);
                                    }
                                    else if mode == "name" && listed_device.alias.replace("-",":") != listed_device.addr.to_string(){
                                        devices_list.push(listed_device);
                                    }
                                }
                                None =>{
                                    devices_list.push(listed_device);
                                }
                            }
                        }
                    }
                    AdapterEvent::DeviceRemoved(addr) => {
                        let device = adapter.device(addr)?;
                        {
                        let mut devices_list = devices.write().unwrap();

                        // this is not really efficent
                        let index = devices_list.iter().position(|x| x.addr == device.address());
                        match index{
                            Some(index) => {
                                devices_list.remove(index);
                            }
                            None => {}
                        }
                        }

                    }
                    AdapterEvent::PropertyChanged(_property) => {
                        // hohnestly not sure what I should do here
                    }
                }
            }

            _ = &mut rx =>{
                let mut devices_list = devices.write().unwrap();

                devices_list.retain(|x| x.alias == "");

                println!("Stopped discovery");
                return Ok(());
            }
            
        }
        let mut devices_list = devices.write().unwrap();
        let mode = mode_thread.read().unwrap().clone();


        
        if mode_temp != mode{
            match mode{
                Some(mode) => {
                    if mode == "name"{
                        devices_list.retain(|x| x.alias.replace("-",":") != x.addr.to_string());
                    }
                }
                None => {}
            }
        } 
        mode_temp = mode_thread.write().unwrap().clone();
        repaint.request_repaint();
    }
}

pub fn print_adapter_state_toggle(state: &ToggleAdapterState,feature:&str) -> Result<()>{
    match state{
        ToggleAdapterState::On => println!("The Adapter is now {}",feature),
        ToggleAdapterState::Off => println!("The Adapter is now not {}", feature)
    }
    Ok(())
}

pub async fn print_device_actions(data:&(DeviceActionResult,Device), feature:&str) -> Result<()>{
    let (action,device) = data;
    match action{
        DeviceActionResult::Success => println!("Successfully {} following Device:\n\tName: {:?}\n\tAddress: {}",feature, device.name().await?,device.remote_address().await?),
        DeviceActionResult::AlreadyDone => println!("Following device is already {}:\n\tName: {:?}\n\tAddress: {}",feature, device.name().await?, device.remote_address().await?),
        DeviceActionResult::NotConnected => println!("Device is not connected:\nName: {:?}\n\tAddress: {}", device.name().await?, device.remote_address().await?),
        DeviceActionResult::DeviceNotFound => println!("Device is not known and needs to be discovered first."),
        DeviceActionResult::DeviceRemoved => println!("Removed the following device:\n\tAddress: {}", device.address()),
    }
    Ok(())
}

pub fn print_set_adapter_results(data: &(SetAdapterResult, String)) -> Result<()>{
    let (result,adapter_name) = data;
    match result{
        SetAdapterResult::AlreadySet => println!("Adapter '{}' is already used",adapter_name),
        SetAdapterResult::DefaultSet => println!("Default Adapter '{}' is now used",adapter_name),
        SetAdapterResult::Changed => println!("Adapter '{}' is now used for all actions", adapter_name),
        SetAdapterResult::NotFound => println!("Adapter with the name '{}' is not found", adapter_name),
    }
    Ok(())
}