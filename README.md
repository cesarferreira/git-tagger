# git-tagger

> Interactive tool that helps with your git tagging by suggesting versions

<img src="extra/ss.png" width="100%">

After it pushes the tag it opens a prefilled GitHub Releases draft with the list of commits since the previous tag.

<img src="extra/releases.png" width="100%">

## Install

Requires [Rust](https://rustup.rs) and `~/.cargo/bin` on your `PATH`.

```sh
cargo install --git https://github.com/cesarferreira/git-tagger
```

## Usage

```
tag [COMMAND]

Commands:
  patch | minor | major | prepatch | preminor | premajor | prerelease
  notes [FROM] [TO]   (aliases: commits, releasenotes)
  about
```

```sh
tag                  # interactive UI
tag patch
tag prerelease
tag notes            # commits since the last tag
tag notes 0.5.1      # commits between 0.5.1 and HEAD
tag notes 0.5.1 1.0.0
```

## Interactive UI

Run `tag` without arguments to launch the interactive UI that guides you through pushing a new tag.

<img src="extra/animation.gif" width="100%" />

The demo is recorded with `k7` from [`extra/demo.tape`](extra/demo.tape).

## Shoutout

Inspired by the amazing [sindresorhus](https://github.com/sindresorhus)'s [np](https://github.com/sindresorhus/np) - A better `npm publish` tool

## Maintainers

- [Cesar Ferreira](http://cesarferreira.com)

## License

MIT
