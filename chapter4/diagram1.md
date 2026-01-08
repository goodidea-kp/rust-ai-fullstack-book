┌─────────────────────────────────────────────────────────────────────────┐
│ MAIN THREAD (tokio runtime)                                             │
│                                                                         │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │ main() async                                                     │   │
│  │                                                                  │   │
│  │  1. Create DB Pool: PgPool                                       │   │
│  │     └─> Arc<PostgresEntityRepository>                            │   │
│  │                                                                  │   │
│  │  2. Create Channels:                                             │   │
│  │     - mpsc::channel(100) → (tx, rx)                              │   │
│  │     - broadcast::channel(10) → (shutdown_tx, shutdown_rx)        │   │
│  │                                                                  │   │
│  │  3. Spawn Tasks ─────────────────────────────────────────────┐   │   │
│  │                                                              │   │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                 │       │
└─────────────────────────────────────────────────────────────────┼───────┘
                                                                  │
                    ┌─────────────────────────────────────────────┴───────┐
                    │                                                     │
                    ▼                                                     ▼
    ┌───────────────────────────────┐             ┌──────────────────────────────────┐
    │ TOKIO TASK 1                  │             │ TOKIO TASK 2                     │
    │ (UseCaseActor)                │             │ (HTTP Server)                    │
    │                               │             │                                  │
    │ Thread: Worker from pool      │             │ Thread: Worker from pool         │
    │ Lifetime: Until shutdown      │             │ Lifetime: Until shutdown         │
    │                               │             │                                  │
    │ ┌───────────────────────────┐ │             │ ┌────────────────────────────┐   │
    │ │ actor.run(rx)             │ │             │ │ TcpListener::bind()        │   │
    │ │                           │ │             │ │                            │   │
    │ │ while let Some(msg) =     │ │             │ │ loop {                     │   │
    │ │   rx.recv().await         │ │             │ │   listener.accept().await  │   │
    │ │ {                         │ │             │ │                            │   │
    │ │   match msg {             │ │             │ │   tokio::spawn(...)  ──────┼───┤
    │ │     CreateEntity => ...   │ │             │ │ }                          │   │
    │ │     UpdateEntity => ...   │ │             │ │                            │   │
    │ │     GetEntity => ...      │ │             │ └────────────────────────────┘   │
    │ │   }                       │ │             │                 │                │
    │ │ }                         │ │             └─────────────────┼────────────────┘
    │ └───────────────────────────┘ │                               │
    │                               │                               │
    │ Owns:                         │                               │
    │ - Arc<dyn EntityRepository>   │                               │
    │ - Receiver<UseCaseMessage>    │                               ▼
    │ - broadcast::Receiver (shutdown)                  ┌────────────────────────┐
    │                               │                   │ TOKIO TASK 3.x         │
    └───────────────────────────────┘                   │ (HTTP Connection)      │
                    ▲                                   │                        │
                    │                                   │ Thread: Worker         │
                    │ Messages via mpsc                 │ Lifetime: Per request  │
                    │                                   │                        │
                    │                                   │ ┌──────────────────┐   │
    ┌───────────────┴──────────┐                        │ │ handle_request() │   │
    │ HTTP Handler calls       │                        │ │                  │   │
    │ UseCaseHandle methods    │◄───────────────────────┤ │ Reads request    │   │
    │                          │                        │ │ Parses JSON      │   │
    │ .create_entity()         │                        │ │ Calls use case───┼───┤
    │ .update_entity()         │                        │ │ Returns response │   │
    │ .get_entity()            │                        │ └──────────────────┘   │
    │                          │                        │                        │
    │ Sends message via        │                        │ Owns:                  │
    │ mpsc::Sender             │                        │ - Arc<AppState>        │
    │                          │                        │   └─ UseCaseHandle     │
    └──────────────────────────┘                        │      └─ mpsc::Sender   │
                                                        │ - Request<Incoming>    │
                                                        │                        │
                                                        └────────────────────────┘