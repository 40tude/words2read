## Intro
* This is a tool for my blog ([40tude.fr](https://www.40tude.fr/))
* It evaluates, in a markdown file, the number of words which will be read once the post (in .md format) is converted into html (think about Jekyll for GitHub for example)
* Can help to decide if it is time to split the post in 2
* Basically the app opens the markdown file, removes what the reader will not read, then counts the remaining words
* If the count is above the limit (3_000) then the first string after the limit is displayed. This helps to find it later.

### What is removed
* Front matter (only at the start of the file)
* HTML comments
* Code blocks (fenced, also indented) and inline code
* Markdown images `![alt](path)`
* `<img>` and `<iframe>` tags, even when their attributes span several lines: `alt` and video `title` are not counted
* Other HTML tags (the tag only, its text content is kept)
* Kramdown IAL `{: ...}`, Liquid tags `{% ... %}`, footnote markers, blockquote markers, tables, horizontal rules

### What is counted
* Plain text
* Link text (the URL is dropped)
* `<figcaption>` text






## Install
```Powershell
cargo install --path .
```
The binary will be in `C:\Users\phili\.cargo\bin\words2read.exe`

## Usage
* `words2read ./mandelbrot_multithread.md`
* `words2read "C:\Users\phili\OneDrive\Documents\40tude.github.io\docs\06_programmation\rust\011_api_heroku\api_heroku.md"`


## Uninstall

```powershell
cargo uninstall words2read
```

## During development
* `cargo run -- my_file.md`

## Tests
```powershell
cargo test
```
Unit tests live at the bottom of `src/main.rs`.






## About contributions
This project is developed for personal and educational purposes. Feel free to explore and use it to enhance your own learning in Rust and algorithm.

Given the nature of the project, external contributions are not actively sought nor encouraged. However, constructive feedback aimed at improving the project (in terms of speed, accuracy, comprehensiveness, etc.) is welcome. Please note that this project is being created as a hobby and is unlikely to be maintained once my initial goal has been achieved.