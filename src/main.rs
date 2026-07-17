use std::io;
use std::process::exit;
use rand::Rng;

fn parse_coordinates(input: &str) -> Option<(usize, usize)> {
    let parts: Vec<&str> = input.trim().split(',').collect();
    if parts.len() != 2 {
        return None;
    }

    let row: usize = parts[0].trim().parse().ok()?;
    let column: usize = parts[1].trim().parse().ok()?;

    if row < 3 && column < 3 {
        Some((row, column))
    } else {
        None
    }
}

fn render_board(board: &Vec<Vec<i32>>) -> String {
    let mut rows: Vec<String> = Vec::new();
    for row_index in 0..3 {
        let mut row_symbols: Vec<String> = Vec::new();
        for col_index in 0..3 {
            let cell_value: i32 = board[row_index][col_index];
            let symbol = match cell_value {
                1 => "X",
                2 => "O",
                _ => ".",
            };
            row_symbols.push(symbol.to_string());
        }
        rows.push(row_symbols.join(" "));
    }

    // join rows with newline so it prints a grid
    rows.join("\n")
}

fn win_check(board: &Vec<Vec<i32>>) -> Option<i32> {
    let size = board.len();

    // Check all rows
    for row in board {
        let first_value = row[0];
        if first_value != 0 && row.iter().all(|&cell| cell == first_value) {
            return Some(first_value);
        }
    }

    // Check all columns
    for col in 0..size {
        let first_value = board[0][col];
        if first_value != 0 && (0..size).all(|row| board[row][col] == first_value) {
            return Some(first_value);
        }
    }

    // Check main diagonal (top-left to bottom-right)
    let first_value = board[0][0];
    if first_value != 0 && (0..size).all(|i| board[i][i] == first_value) {
        return Some(first_value);
    }

    // Check anti-diagonal (top-right to bottom-left)
    let first_value = board[0][size - 1];
    if first_value != 0 && (0..size).all(|i| board[i][size - 1 - i] == first_value) {
        return Some(first_value);
    }

    None // no winner found
}

fn board_is_full(board: &Vec<Vec<i32>>) -> bool {
    board.iter().all(|row| row.iter().all(|&cell| cell != 0))
}

fn player_move(board: &mut Vec<Vec<i32>>, player_internal_symbol: i32) {
    loop {
        let mut input: String = String::new();
        println!("\nEnter your move (row,col e.g. 0,2)");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match parse_coordinates(&input) {
            Some((row, column)) if board[row][column] == 0 => {
                board[row][column] = player_internal_symbol;
                break;
            }
            Some(_) => println!("\nThat cell is already taken, try again"),
            None => println!("\nInvalid input, use the format row,col e.g. 0,2"),
        }
    }
}

fn cpu_move(board: &mut Vec<Vec<i32>>, cpu_internal_symbol: i32) {
    let row: usize;
    let column: usize;

    loop {
        let _row: usize = rand::thread_rng().gen_range(0..=2) as usize;
        let _column: usize = rand::thread_rng().gen_range(0..=2) as usize;

        // an empty cell is 0, so only place on cells that are still empty
        if board[_row][_column] == 0 {
            row = _row;
            column = _column;
            break;
        }
    }

    board[row][column] = cpu_internal_symbol;
}

fn player_init(input: &str) -> i32 {
    match input {
        "X" => 1, // 1 = X
        "O" => 2, // 2 = O
        _ => {
            println!("\nDefaulting to X...");
            1
        }
    }
}

fn cpu_init(player_internal_symbol: i32) -> i32 {
    match player_internal_symbol {
        1 => 2, // player is X, so cpu is O
        2 => 1, // player is O, so cpu is X
        _ => {
            println!("\nDefaulting to O...");
            2
        }
    }
}

fn win_game(winner: i32) {
    match winner {
        1 => {
            println!("\nX won!");
            exit(0);
        }
        2 => {
            println!("\nO won!");
            exit(0);
        }
        _ => {
            exit(1);
        }
    }
}

fn main() {
    // board initialization
    let mut board: Vec<Vec<i32>> = vec![
        vec![0, 0, 0],
        vec![0, 0, 0],
        vec![0, 0, 0],
    ];

    let mut player_external_symbol: String = String::new();
    println!("\nWould you like to play as X or O?");
    io::stdin()
        .read_line(&mut player_external_symbol)
        .expect("Failed to read line");

    let player_internal_symbol: i32 = player_init(player_external_symbol.trim());
    let cpu_internal_symbol: i32 = cpu_init(player_internal_symbol);

    // X always moves first, regardless of who is playing X
    let mut is_players_turn: bool = player_internal_symbol == 1;

    loop {
        let board_text: String = render_board(&board);
        println!("\n{}", board_text);

        if let Some(winner) = win_check(&board) {
            win_game(winner);
        }

        if board_is_full(&board) {
            println!("\nIt's a tie!");
            exit(0);
        }

        if is_players_turn {
            player_move(&mut board, player_internal_symbol);
        } else {
            cpu_move(&mut board, cpu_internal_symbol);
        }

        is_players_turn = !is_players_turn;
    }
}