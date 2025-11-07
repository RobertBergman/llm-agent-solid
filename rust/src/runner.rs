/**
 * Agent runner - handles the interactive loop.
 *
 * SRP (Single Responsibility Principle):
 * - This struct has ONE job: handle user interaction
 * - It doesn't know about LLMs, tools, or contexts
 * - It just asks for input and displays output
 */

use crate::agent::Agent;
use std::io::{self, Write};

/**
 * SRP: Handles ONLY the interactive loop
 */
pub struct AgentRunner<'a> {
    agent: Agent<'a>,
}

impl<'a> AgentRunner<'a> {
    /// Create a new agent runner
    pub fn new(agent: Agent<'a>) -> Self {
        Self { agent }
    }

    /// Main conversation loop
    pub async fn run(&mut self) -> anyhow::Result<()> {
        println!("Simple Agent (type 'quit' to exit)");
        println!("{}", "=".repeat(50));

        loop {
            print!("\n> ");
            io::stdout().flush()?;

            let mut user_input = String::new();
            io::stdin().read_line(&mut user_input)?;
            let user_input = user_input.trim();

            if user_input.is_empty() {
                continue;
            }

            if ["quit", "exit", "q"].contains(&user_input.to_lowercase().as_str()) {
                println!("Goodbye!");
                break;
            }

            match self.agent.process(user_input).await {
                Ok(result) => {
                    println!("\n>>> {}", result);
                }
                Err(e) => {
                    eprintln!("\nError: {}", e);
                }
            }
        }

        Ok(())
    }
}
