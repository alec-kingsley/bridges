# Bridges

A 2-player computer board game, 

## Running

Download the CLI from the main [Terminal Games repository](https://github.com/terminal-games/terminal-games)
and rename it to `tgc`

Then build the project with
```sh
cargo build --target wasm32-wasip1 --release
```

and run with
```sh
./tgc ./target/wasm32-wasip1/release/rust-ratatui-template.wasm
```

## Rules

The goal of the game is to get the most territory.

Player 1 is red, while Player 2 is blue. Red begins.

On each turn, a player must find an empty space 2 tiles away from one of their tiles in any cardinal direction. That tile and the tile between the player's tile and that space will be filled with their color, even if the middle tile is the opposite player's color.

If a player's color completely encloses an area, it gets filled with their color.

If one player cannot move, they are out of the game.

The game ends when neither player can move.
