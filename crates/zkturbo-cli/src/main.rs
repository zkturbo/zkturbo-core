use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod commands;
mod config;

use commands::{prove, setup, verify, benchmark};
use config::Config;

#[derive(Parser)]
#[command(name = "zkturbo")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    #[arg(short, long, global = true, help = "Enable verbose output")]
    verbose: bool,
    
    #[arg(short, long, global = true, help = "Config file path")]
    config: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Generate trusted setup parameters")]
    Setup {
        #[arg(short, long, help = "Circuit file path")]
        circuit: String,
        
        #[arg(short, long, help = "Output directory for keys")]
        output: String,
        
        #[arg(long, help = "Proof system (groth16, plonk)")]
        system: Option<String>,
    },
    
    #[command(about = "Generate a zero-knowledge proof")]
    Prove {
        #[arg(short, long, help = "Proving key path")]
        proving_key: String,
        
        #[arg(short, long, help = "Circuit file path")]
        circuit: String,
        
        #[arg(short, long, help = "Witness file path")]
        witness: String,
        
        #[arg(short, long, help = "Output proof file")]
        output: String,
        
        #[arg(long, help = "Use GPU acceleration")]
        gpu: bool,
    },
    
    #[command(about = "Verify a zero-knowledge proof")]
    Verify {
        #[arg(short, long, help = "Verifying key path")]
        verifying_key: String,
        
        #[arg(short, long, help = "Proof file path")]
        proof: String,
        
        #[arg(short, long, help = "Public inputs file")]
        public_inputs: String,
    },
    
    #[command(about = "Run performance benchmarks")]
    Benchmark {
        #[arg(short, long, help = "Circuit size (constraints)")]
        size: Option<usize>,
        
        #[arg(short, long, help = "Number of iterations")]
        iterations: Option<usize>,
        
        #[arg(long, help = "Compare with GPU")]
        gpu_comparison: bool,
        
        #[arg(short, long, help = "Output format (json, table)")]
        format: Option<String>,
    },
    
    #[command(about = "Show configuration")]
    Config {
        #[arg(long, help = "Show default config")]
        show_default: bool,
        
        #[arg(long, help = "Initialize config file")]
        init: bool,
    },
    
    #[command(about = "Show version and system info")]
    Info,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    let log_level = if cli.verbose {
        Level::DEBUG
    } else {
        Level::INFO
    };
    
    let subscriber = FmtSubscriber::builder()
        .with_max_level(log_level)
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false)
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)?;
    
    let config = if let Some(config_path) = cli.config {
        Config::from_file(&config_path)?
    } else {
        Config::default()
    };
    
    match cli.command {
        Commands::Setup { circuit, output, system } => {
            info!("Setting up trusted parameters...");
            setup::execute(circuit, output, system)?;
        }
        
        Commands::Prove { proving_key, circuit, witness, output, gpu } => {
            info!("Generating proof...");
            prove::execute(proving_key, circuit, witness, output, gpu)?;
        }
        
        Commands::Verify { verifying_key, proof, public_inputs } => {
            info!("Verifying proof...");
            let valid = verify::execute(verifying_key, proof, public_inputs)?;
            if valid {
                println!("✅ Proof is VALID");
            } else {
                println!("❌ Proof is INVALID");
                std::process::exit(1);
            }
        }
        
        Commands::Benchmark { size, iterations, gpu_comparison, format } => {
            info!("Running benchmarks...");
            benchmark::execute(size, iterations, gpu_comparison, format)?;
        }
        
        Commands::Config { show_default, init } => {
            if show_default {
                let default_config = Config::default();
                println!("{}", toml::to_string_pretty(&default_config)?);
            } else if init {
                config::initialize_config()?;
                println!("✅ Config file initialized");
            }
        }
        
        Commands::Info => {
            print_info();
        }
    }
    
    Ok(())
}

fn print_info() {
    println!("ZK Turbo CLI v{}", env!("CARGO_PKG_VERSION"));
    println!("Rust: {}", rustc_version());
    println!("Features:");
    
    #[cfg(feature = "cuda")]
    println!("  ✅ CUDA support");
    #[cfg(not(feature = "cuda"))]
    println!("  ❌ CUDA support");
    
    #[cfg(feature = "opencl")]
    println!("  ✅ OpenCL support");
    #[cfg(not(feature = "opencl"))]
    println!("  ❌ OpenCL support");
    
    println!("CPU cores: {}", num_cpus::get());
}

fn rustc_version() -> String {
    std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}