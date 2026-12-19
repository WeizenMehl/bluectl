use anyhow::Result;
use bluectl::{
    BluetoothContext, connect, disconnect, init, pair, remove_device, set_adapter, status,
    toggle_discoverable, toggle_discovery, toggle_pairable, toggle_powered,
    FilterMode, ListedDevice, track_discovered_devices,
};
use bluer::{Address};
use clap::{CommandFactory, Parser, Subcommand};
use std::{env::args_os, path::PathBuf, time::Duration};
use tokio::sync::{oneshot::{Sender, channel}, watch};
use reedline::{ExternalPrinter, Reedline, RepaintSignal, Signal};
use std::sync::{Arc, RwLock};
use shlex::split;

mod prompt;
use prompt::CustomPrompt;

mod output;
use output::{
    print_adapter_state_toggle, print_device_actions, print_discovery_stream,
    print_set_adapter_results, print_status,

};

/// A CLI Bluetooth manager
#[derive(Parser)]
#[command(name = "bluectl")]
pub struct  Cli{
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands{
    /// Show the state of all adapters
    Status,

    /// Select the adapter used for all action
    SetAdapter{
        /// Name of the adapter, e.g. hci0
        adapter_name: String,
    },

    /// Turn the adapter on or off
    TogglePowered,

    /// Toggle if the adapter can be discoverd by other devces
    ToggleDiscoverable,

    /// Toggle if the adapter is pairable
    TogglePairable,

    /// Start/stop discovery, or change which devices are shown
    /// Without MODE, discovery is toggled. With MODE while discovery is
    /// running, only the filter changes
    ToggleDiscoveryStream{
        /// Which devices to show; without it the discovery is toggled off/on [name;all]
        mode: Option<FilterMode>,
    },

    /// Pair an devi/// The address of the devices that you want to connect withces with an specific address
    Pair{
        /// The address of the devices that you want to pair with
        addr: Address,
    },

    /// Connect with an device with an specific address
    Connect{
        /// The address of the devices that you want to connect with
        addr: Address,
    },

    /// Disconnect from an device with an specific address
    Disconnect{
        /// The address of the devices you want to disconnect
        addr: Address,
    },

    /// Remove an device
    /// To be able to pair or connect with this devices again you need to discover it first
    RemoveDevice{
        /// The address of the devices you want removed
        addr: Address,
    },
}

#[tokio::main]
async fn main() -> Result<()> {

    let app_context = init().await?;
    let mut bluetooth_context = app_context.bluetooth_context;
    let mut state_dir = app_context.state_dir;
    let mut sender: Option<Sender<bool>> = None;

    let printer:ExternalPrinter<String> = ExternalPrinter::new(100);

    let mut line_editor = Reedline::create()
        .with_external_printer(printer)
        .with_poll_interval(Duration::from_millis(100));

    let repaint = line_editor.repaint_signal();

    let device_list = Arc::new(RwLock::new(Vec::new()));
    let (mode_tx, mode_rx) = watch::channel(FilterMode::default());


    let device = device_list.clone();
    
    let prompt = CustomPrompt {device_list:device,mode: mode_rx};
    if args_os().len() > 1{
        let args = Cli::parse();
        call_commands(args, &mut bluetooth_context,&mut state_dir ,&mut sender, &repaint, device_list, &mode_tx).await?;
    }
    else{
        loop {
            let mut command: Vec<String> = vec!["bluectl".to_string()];

            let sig = line_editor.read_line(&prompt);

            match sig {
            Ok(Signal::Success(buffer)) => {
                command.extend(split(&buffer).unwrap());
                match command[1].as_str(){
                "exit" => {
                    return Ok(());
                }
                "help" => {
                    let mut cmd = Cli::command();
                    let mut output = Vec::new();

                    cmd.write_help(&mut output)?;

                    println!("{}", String::from_utf8_lossy(&output));
                }

                &_ => {
                    match Cli::try_parse_from(command) {
                        Ok(args) => {
                            match call_commands(args, &mut bluetooth_context,&mut state_dir ,&mut sender, &repaint, device_list.clone(), &mode_tx).await{
                                Ok(None) => {}
                                Ok(tx) => sender = tx,
                                Err(err) => println!("{}",err),
                            }
                        }
                        Err(err) => {
                            println!("{}",err);
                        }
                    }

                }
            }
                
            }
            Ok(Signal::CtrlD) | Ok(Signal::CtrlC(_)) => {
                println!("\nAborted!");
                break;
            }
            x => {
                println!("Event: {:?}", x);
            }
            }
        }
    }
    Ok(())
}


pub async fn call_commands(
    args: Cli,
    mut bluetooth_context: &mut BluetoothContext,
    state_dir: &mut PathBuf,
    sender: &mut Option<Sender<bool>>,
    repaint: &RepaintSignal,
    device_list: Arc<RwLock<Vec<ListedDevice>>>,
    mode_tx: &watch::Sender<FilterMode>
    ) -> Result<Option<Sender<bool>>>{
    match args.command{
        Commands::Status => print_status(&status(&bluetooth_context).await?)?,
        Commands::SetAdapter {adapter_name} => print_set_adapter_results(&set_adapter(&mut bluetooth_context,state_dir, &adapter_name).await?)?,
        Commands::TogglePowered => print_adapter_state_toggle(&toggle_powered(&bluetooth_context).await?, "powered")?,
        Commands::ToggleDiscoverable => print_adapter_state_toggle(&toggle_discoverable(&bluetooth_context).await?, "discoverable")?,
        Commands::TogglePairable => print_adapter_state_toggle(&toggle_pairable(&bluetooth_context).await?, "pairable")?,
        Commands::ToggleDiscoveryStream{mode} => {
            mode_tx.send_replace(mode.unwrap_or_default());
            match toggle_discovery(&bluetooth_context).await{
                Ok(Some(discovery_stream)) => {
                    let (tx, rx) = channel::<bool>();

                    if args_os().len() > 1{
                        print_discovery_stream(discovery_stream,&bluetooth_context.adapter).await?;
                    }

                    else{
                        let adapter = bluetooth_context.adapter.clone();
                        let redraw = repaint.clone();

                        tokio::spawn(async move {
                            track_discovered_devices(discovery_stream, &adapter, rx, device_list, move || redraw.request_repaint())
                                .await
                                .expect("Couldnt start discovery");
                            println!("Stopped discovery");
                        }); 
                    }

                    return Ok(Some(tx));
                }
                Ok(None) => {
                    if mode.is_some(){
                        return Ok(None);
                    }
                    else if let Some(tx) = sender.take(){
                        tx.send(true).unwrap();
                    }
                }
                Err(e) => println!("Error:{}", e),  
            }
        },
        Commands::Pair {addr} => print_device_actions(&pair(&bluetooth_context, addr).await?, "paired").await?,
        Commands::Connect { addr } => print_device_actions(&connect(&bluetooth_context, addr).await?, "connected").await?,
        Commands::Disconnect { addr } => print_device_actions(&disconnect(&bluetooth_context, addr).await?, "disconnected").await?,
        Commands::RemoveDevice { addr } => print_device_actions(&remove_device(&bluetooth_context, addr).await?, "removed").await?,
        }
    Ok(None)
}