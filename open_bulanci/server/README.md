# Open Bulánci multiplayer

Build the server from the `open_bulanci` workspace with a matching client checkout. The server runs the simulation without a renderer or audio device. Players still need their own game data. For a community match every player needs the same `.eap` file for its graphics and sounds.

```sh
cargo build --locked --release -p bulanci_server
cargo test --locked -p bulanci_server
```

The executable is `target/release/bulanci_server` or `bulanci_server.exe` on Windows. If you set `CARGO_TARGET_DIR`, look in its `release` directory. The examples assume the server and client binaries are on your path.

| Service | Native UDP | Browser TCP | Who runs the match |
| --- | ---: | ---: | --- |
| Dedicated server | 34568 | 34569 | Server process |
| Broker with a native host | 34569 | 34570 | Hosting player |
| Broker with a browser host | 34569 | 34570 | Broker process |
| Native LAN host | 34568 | — | Hosting player |
| Dedicated arena | 34571 | 34572 | Server process |
| Native arena host | 34571 | — | Hosting player |

For [arena hosting and cross-play](../docs/arenas.md#host-and-join), use `bulanci_server --arena royale` or `bulanci_server --arena competitive --economy --map castle`. An arena broker uses the same ports and room quota as classic rooms. A dedicated arena can register with it using `--rendezvous ADDRESS:PORT --room CODE`.

The following sections cover the classic game.

## Dedicated match

```sh
bulanci_server --bind 0.0.0.0:34568 --name Arena --players 4 --map 65855 --mode score --limit 10
```

Join from two machines with two local players each, replacing `192.168.1.20` with the server address.

```sh
bulanci_client --join 192.168.1.20:34568 --players 2 --name Alice
bulanci_client --join 192.168.1.20:34568 --players 2 --name Bob
```

A dedicated match starts once all seats are filled and all participants have acknowledged the initial state. Each connection owns one to three seats. The server allows two to four players in total. Leaving before the start frees the seats. An active match rejects new players. After everyone leaves, the dedicated server opens a fresh lobby.

Choosing **Konec hry** from the pause menu ends the round for everyone. On the score screen, choose a rematch to ready all players sharing your connection. The next round starts in the same room once everyone is ready. It keeps the seats, colors, level and rules and starts a fresh recording. Leaving while others wait cancels the rematch and releases their seats.

| Option | Meaning |
| --- | --- |
| `--players 2` | Total seats, including everyone sharing a keyboard |
| `--map 65855` | Stock level key, 65855 through 65860 |
| `--level Maps/Arena.eap` | Community level file in place of `--map` |
| `--mode time --limit 180` | Seconds for `time`, kills for `score`, lives for `deaths`. The limit ranges from 1 to 9999 |
| `--weapons all` | Use `basic` for the limited weapon set |
| `--seed 1` | Deterministic match seed |
| `--no-countdown` | Begin play immediately |
| `--input-delay 3` | Input lead in 60 Hz ticks. Accepts 0 through 59, with at least one tick in practice. Clients add lead for measured round-trip time and jitter |

## LAN play

A native player can host without a separate server. In the menu, choose **Vytvořit**, select more total players than local players and choose **Místní síť (LAN)**. Guests can use **Připojit se** and leave the address blank to find the host.

Menu hosts can change the map and rules while the room fills. Each connection owns its players' names, colors and controls. Use distinct names. The room lists the six built-in levels and the community maps installed by everyone. The host presses **Start** when all seats are occupied. Guests then press **Start** to confirm. These controls also work in online rooms.

The following commands skip the menus and start the match automatically when all seats are filled. A command-line guest joining a room created in the menu confirms automatically when the host presses **Start**.

```sh
bulanci_client --host --players 1 --total 3 --level 1 --name Alice
bulanci_client --join 192.168.1.20:34568 --players 2 --name Bob
```

The LAN browser sends IPv4 broadcasts on the default game port and lists open lobbies with player counts and map details. Use direct IP entry across subnets, with a custom port or when broadcasts are blocked. For local-only testing bind the server to `127.0.0.1:34568`. IPv6 addresses with ports use brackets, for example `[::1]:34568`.

## Internet rooms

Run a broker on a machine the players can reach. Forward UDP 34569 to it if it sits behind a router. Replace `203.0.113.10` in the examples with the public broker address.

```sh
bulanci_server --broker --bind 0.0.0.0:34569
bulanci_client --host --broker 203.0.113.10:34569 --room blue --players 1 --total 2
bulanci_client --join --broker 203.0.113.10:34569 --room blue --players 1
```

Room codes are case-sensitive and use 1 to 32 ASCII letters, digits, hyphens or underscores. To advertise a dedicated server under a code, add `--rendezvous 203.0.113.10:34569 --room blue` to its command. Leave the dedicated server's own UDP port reachable for direct joins.

The broker exchanges observed UDP endpoints. Native peers probe each other from the same sockets used for registration. They try a direct path for 500 ms and switch to relay if it fails. Probes continue during relay. A direct path with no probe acknowledgement for 1.5 seconds falls back to relay. When probes still arrive but a full window of gameplay frames stalls through repeated retries, the client briefly requests relay delivery before testing direct play again. Use `--relay-only` on the broker to force this route for all peer rooms. Native players still need UDP connectivity to the broker. The broker speaks the game's own protocol and provides no ICE, STUN or TURN service.

## Browser connections

Each service opens a WebSocket gateway on TCP one port above its UDP port. Browser players can enter the dedicated address `ws://192.168.1.20:34569` to join a match, or use the Internet option with `ws://192.168.1.20:34570` and the broker room code. For a bare server address, enter the UDP port and the web client adds one. A complete WebSocket URL uses the stated TCP port.

For an HTTPS site, put the gateway behind a TLS endpoint that forwards WebSocket upgrades and binary messages. For example, run the broker with `--ws 127.0.0.1:34570` and proxy `wss://games.example.org/play` to its local TCP port. Expose the UDP port separately for native players. Use `--no-ws` when all clients are native. The built-in gateway serves plain WebSocket connections only.

Creating a browser room uses a broker gateway. The broker runs its authority in process, accepts the level script and simulation metadata, and releases the room when its creator leaves. Native clients can join the same code over UDP. The default `--hosted-rooms 4` counts both active hosted rooms and pending uploads. Set it to 0 to disable managed hosting or choose a limit up to 16. A room description is limited to 2 MiB before compression.

## How the game handles latency

The host runs the match at 60 ticks per second. It confirms the controls for every occupied seat, game commands and a hash of the resulting state. Every client runs the same simulation from the same starting checkpoint. The host can be a native player, a dedicated server or a room running inside the broker.

The client follows the command prediction model in [Valve’s Source SDK](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/game/client/prediction.cpp). It timestamps local input, adjusts the lead using round-trip time and jitter, and predicts movement and firing immediately. When a batch of confirmed ticks arrives, the client checks each tick in order. If a prediction was wrong, it runs the outstanding commands again from the verified state. The recording contains only confirmed ticks.

Bulánci shots travel across the map. The host resolves movement, cover and projectile impacts in simulation order. When a recently active player misses an input deadline, the host allows up to two ticks for the missing command to arrive. Once the host confirms a tick, a late packet cannot change the result.

Each local player has a separate visual correction that fades over 100 ms. Remote movement uses a buffer of one to six confirmed ticks, depending on arrival timing. Teleports and respawns break the movement history. These visual adjustments stay out of hit detection and saved replays.

## Interrupted play

Leave the client open during a brief outage. A silent connection times out after 12 seconds. When the gateway detects an unexpected WebSocket close, it holds the seats for three seconds so the same browser page can reconnect. The original seats, colors and pause ownership stay together. Leaving explicitly releases them immediately. Reloading the page or restarting a client loses its in-memory reservation.

Switching apps or tabs during a menu-started match opens the pause dialog. The client can service the room without drawing the game. Android stops these background updates after 12 seconds to conserve battery. An operating system or browser can suspend the app or block network traffic sooner, so return promptly and resume the match.

The client requests the ticks missing from its buffer. For five seconds after a gap report, the host also includes the previous two ticks in live packets to that connection when they fit. Recovery packets carry up to 16 ticks and stay within 1,200 bytes. A longer interruption can trigger a fresh checkpoint. If the checkpoint leaves a gap in the local recording, the client sends the last tick it kept and its state hash. When both match, the host sends only the commands and hashes that follow that tick. A client with no matching checkpoint can still download the current replay part. Play continues during either transfer.

To keep a recording, run `bulanci_client --join 192.168.1.20:34568 --record match.obr`. After the match, run `bulanci_client --verify-replay match.obr` to check every tick.

## Server recordings

Pass `--record-dir DIR` to save a recording on the machine that runs the match.

```sh
bulanci_server --players 4 --record-dir replays
bulanci_server --broker --record-dir replays
```

A dedicated server records its own matches. A broker records rooms it hosts for browser players. For a native peer room, use `--record` on a client, even when the broker relays packets.

The server writes the confirmed inputs, commands and hashes on a background thread. Each rematch gets a new match number. Four-hour parts share that number and have consecutive part numbers. A completed file appears in the directory with the extension `.obr`. If a room closes early, the last part ends at the final confirmed tick. A lobby that never started produces no file.

Use `bulanci_client --verify-replay FILE.obr` to check a recording or `bulanci_client --replay FILE.obr` to watch it. Keep the matching client build and any community map used by the game. Stop the server after the save message appears to keep the last recording.

## Connection checks

- A simulation or protocol mismatch requires matching server, broker and client builds. A map mismatch requires the same edition of the community file. Native clients can select its directory with `--maps DIR`.
- A room that cannot be found may have closed, be using another broker, or still be uploading its setup. Check the code and endpoint. A full or started room cannot accept extra seats.
- A browser that can reach the game page still needs a working WebSocket route. Check the gateway's printed TCP address, the URL scheme and the upgrade path.
- Network traffic uses short-lived room and session tokens. The game has no account authentication, and native UDP traffic is unencrypted. Run in an environment appropriate for the intended players.
- Run `cargo test --locked -p bulanci_server --test network` to exercise local sockets, relay fallback, dropped packets, variable latency, mixed seats and recorded results. These tests run entirely on one machine.
