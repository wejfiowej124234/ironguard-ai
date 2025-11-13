# IronGuard AI Architecture

## System Overview

```
Attack AI <-> WASM Sandbox <-> Defense AI
    ↓             ↓              ↓
  DQN          Battle         DQN
 Network      Simulation     Network
```

## Components

### 1. Common (`crates/common`)
- Shared types
- State representations
- Results

### 2. Offensive AI (`crates/offensive-ai`)
- Attack agent (DQN)
- Attack library
- Red team logic

### 3. Defensive AI (`crates/defensive-ai`)
- Defense agent (DQN)
- Defense strategies
- Blue team logic

### 4. Self-Play (`crates/self-play`)
- Battle arena
- Sandbox environment
- Training orchestrator
- Replay buffer

## Data Flow

TODO: Complete after implementation

