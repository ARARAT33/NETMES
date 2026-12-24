use anyhow::{Context, Result};
use clap::Parser;
use futures::StreamExt;
use libp2p::{
    gossipsub, identify, identity,
    kad::{self, store::MemoryStore},
    noise, ping,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, Multiaddr, SwarmBuilder,
};
use std::{path::PathBuf, time::Duration};
use tokio::io::{AsyncBufReadExt, BufReader};

#[derive(Debug, Parser)]
#[command(
    name = "netmes-node",
    version,
    about = "Run a participant-operated NETMES P2P node"
)]
struct Args {
    /// Local multiaddress to listen on. Use /ip4/0.0.0.0/tcp/0 for an automatically selected port.
    #[arg(long, default_value = "/ip4/0.0.0.0/tcp/0")]
    listen: Multiaddr,
    /// Bootstrap peer multiaddress. May be repeated; no single bootstrap peer is authoritative.
    #[arg(long = "bootstrap")]
    bootstrap: Vec<Multiaddr>,
    /// Public test topic used by this early transport prototype.
    #[arg(long, default_value = "netmes/devnet/announcements")]
    topic: String,
    /// Local directory reserved for persistent node state.
    #[arg(long, default_value = "./netmes-data")]
    data_dir: PathBuf,
    /// Publish one startup announcement, then accept lines from standard input.
    #[arg(long)]
    publish: Option<String>,
}

#[derive(NetworkBehaviour)]
struct NetmesBehaviour {
    gossipsub: gossipsub::Behaviour,
    kademlia: kad::Behaviour<MemoryStore>,
    identify: identify::Behaviour,
    ping: ping::Behaviour,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    std::fs::create_dir_all(&args.data_dir)
        .with_context(|| format!("cannot create data directory {}", args.data_dir.display()))?;

    let key_path = args.data_dir.join("node-identity.ed25519");
    let keypair = load_or_create_identity(&key_path)?;
    let peer_id = keypair.public().to_peer_id();
    println!("NETMES node starting");
    println!("Peer ID: {peer_id}");
    println!("Data directory: {}", args.data_dir.display());

    let topic = gossipsub::IdentTopic::new(args.topic.clone());
    let mut swarm = SwarmBuilder::with_existing_identity(keypair.clone())
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_quic()
        .with_behaviour(|key| {
            let gossip = gossipsub::Behaviour::new(
                gossipsub::MessageAuthenticity::Signed(key.clone()),
                gossipsub::Config::default(),
            )?;
            let local_peer_id = key.public().to_peer_id();
            let store = MemoryStore::new(local_peer_id);
            let kad = kad::Behaviour::new(local_peer_id, store);
            let identify = identify::Behaviour::new(identify::Config::new(
                "netmes/0.1".to_string(),
                key.public(),
            ));
            let ping =
                ping::Behaviour::new(ping::Config::new().with_interval(Duration::from_secs(15)));
            Ok(NetmesBehaviour {
                gossipsub: gossip,
                kademlia: kad,
                identify,
                ping,
            })
        })?
        .build();

    swarm
        .behaviour_mut()
        .gossipsub
        .subscribe(&topic)
        .context("could not subscribe to NETMES topic")?;
    swarm
        .listen_on(args.listen)
        .context("could not start listener")?;

    for address in args.bootstrap {
        if let Some(libp2p::multiaddr::Protocol::P2p(bootstrap_peer)) = address.iter().last() {
            swarm
                .behaviour_mut()
                .kademlia
                .add_address(&bootstrap_peer, address.clone());
        }
        println!("Dialing bootstrap peer: {address}");
        if let Err(error) = swarm.dial(address.clone()) {
            eprintln!("Bootstrap dial failed for {address}: {error}");
        }
    }

    if let Err(error) = swarm.behaviour_mut().kademlia.bootstrap() {
        eprintln!("DHT bootstrap deferred until peers are available: {error}");
    }

    if let Some(message) = args.publish {
        publish(&mut swarm, &topic, message.as_bytes())?;
    }

    println!("Subscribed topic: {}", topic.hash());
    println!("Type a line and press Enter to publish a signed development announcement.");
    let mut stdin = BufReader::new(tokio::io::stdin()).lines();

    loop {
        tokio::select! {
            line = stdin.next_line() => {
                match line? {
                    Some(line) if !line.trim().is_empty() => publish(&mut swarm, &topic, line.as_bytes())?,
                    Some(_) => {},
                    None => break,
                }
            }
            event = swarm.select_next_some() => {
                match event {
                    SwarmEvent::NewListenAddr { address, .. } => println!("Listening on {address}"),
                    SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                        println!("Connected to peer {peer_id}");
                        if let Err(error) = swarm.behaviour_mut().kademlia.bootstrap() {
                            eprintln!("DHT bootstrap deferred: {error}");
                        }
                    }
                    SwarmEvent::ConnectionClosed { peer_id, .. } => println!("Disconnected from peer {peer_id}"),
                    SwarmEvent::Behaviour(event) => println!("Network event: {event:?}"),
                    _ => {}
                }
            }
            _ = tokio::signal::ctrl_c() => {
                println!("Shutting down NETMES node.");
                break;
            }
        }
    }
    Ok(())
}

fn publish(
    swarm: &mut libp2p::Swarm<NetmesBehaviour>,
    topic: &gossipsub::IdentTopic,
    payload: &[u8],
) -> Result<()> {
    swarm
        .behaviour_mut()
        .gossipsub
        .publish(topic.clone(), payload.to_vec())
        .map(|message_id| println!("Published signed announcement: {message_id}"))
        .map_err(|error| anyhow::anyhow!("publish failed: {error}"))
}

fn load_or_create_identity(path: &std::path::Path) -> Result<identity::Keypair> {
    if path.exists() {
        let bytes = std::fs::read(path).context("cannot read node identity")?;
        return identity::Keypair::from_protobuf_encoding(&bytes)
            .context("stored node identity is invalid");
    }
    let keypair = identity::Keypair::generate_ed25519();
    let encoded = keypair
        .to_protobuf_encoding()
        .context("cannot encode node identity")?;
    std::fs::write(path, encoded).context("cannot persist node identity")?;
    Ok(keypair)
}
