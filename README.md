# agnes_cli

A Rust-based command line tool for interacting with the Agnes AI API.

## Setup

1.  Ensure you have an API key for Agnes AI.
2.  Create a file named `api.key` in the root directory and paste your API key into it (default).

## Usage

The tool uses subcommands for different features. You can also specify a custom API key file using the `--api-key-file` or `-a` flag.

```bash
# Use a custom API key file
cargo run -- --api-key-file my_secret.key chat "Hello"
```

### Chat Completion

Send a text prompt to the `agnes-2.0-flash` model.

```bash
# Basic usage
cargo run -- chat "Your prompt here"

# With optional parameters
cargo run -- chat "Your prompt here" --temperature 0.5 --max-tokens 1024
```

### Image Generation

Generate an image using the `agnes-image-2.1-flash` model.

```bash
# Basic usage
cargo run -- image "A futuristic city in the clouds"

# With optional parameters (n=number of images, size=dimensions)
cargo run -- image "A cute cat" --n 1 --size "1024x1024"
```

### Video Generation (Asynchronous)

Generate a video using the `agnes-video-v2.0` model. This is an asynchronous task that returns a Task ID.

```bash
# Basic usage
cargo run -- video "A peaceful waterfall"

# With optional parameters (duration in seconds, resolution)
cargo run -- video "A fast car" --duration 10 --resolution "1080p"
```

## Features

- **Text Model:** `agnes-2.0-flash`
- **Image Model:** `agnes-image-2.1-flash`
- **Video Model:** `agnes-video-v2.0` (Async)
- **OpenAI Compatible:** Uses OpenAI-compatible endpoints for all features.
- **Customizable:** Support for various parameters like temperature, max tokens, image count, size, duration, and resolution.
