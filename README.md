# Connection Doctor

**"The Wi-Fi is connected, but nothing loads."** I built Connection Doctor to help figure out why.

Connection Doctor is a small command-line tool designed for students using campus or shared Wi-Fi. It runs three simple network checks and gives you a diagnosis at the end.

## Why I built it

When the internet stops working, it is not always easy to understand what is causing the problem.

For example, the Wi-Fi might be connected, but the internet connection itself could be down. Sometimes DNS is the problem, or a particular website cannot be reached.

These problems can look very similar in a browser. I wanted to build something that could help tell the difference.

## What it checks

| Step | Check | What happens if it fails? |
|---|---|---|
| 1 | Connect to `1.1.1.1` (a public server) | The internet connection may be unavailable. |
| 2 | Ask DNS to find the address of `google.com` | The connection works, but DNS cannot resolve the domain name. |
| 3 | Connect to the address returned by DNS | DNS works, but the website cannot be reached. It could be blocked or unavailable. |

## Example output

Everything works:

```text
Connection Doctor v0.2
[OK] Connection to 1.1.1.1 works
[OK] DNS can find google.com
[OK] Can connect to google.com

Diagnosis: everything works.
```

Wi-Fi switched off:

```text
Connection Doctor v0.2
[FAIL] Cannot reach 1.1.1.1
[FAIL] DNS cannot find google.com
[FAIL] Cannot connect to google.com

Diagnosis: your connection to the internet is broken. Check your Wi-Fi or router.
```

## Something I changed during development

At first, I also wanted to include a router check.

When I tested it on the university network, the router did not respond on ports 80 and 53, even though the internet was working. This meant the check could report a problem when there was actually nothing wrong.

I decided to remove that check and use a DNS check instead. It made more sense for what I wanted the tool to do.

## How to run

If you have Rust installed, open your terminal and run:

```bash
git clone https://github.com/Favex2/Connection_doctor.git
cd Connection_doctor
cargo run
```

You can also download a Linux binary (`aarch64` or `x86_64`) from the [Releases page](https://github.com/Favex2/Connection_doctor/releases).

For example:

```bash
tar -xzf aarch64-unknown-linux-musl.tar.gz
./connection_doctor
```

## Known limitations

There are still a few things this tool does not handle:

- It only performs three checks and always uses `1.1.1.1` and `google.com`.
- A network that blocks `1.1.1.1` on port 53 can cause a false failure in step 1.
- The Linux binaries are built using a GitHub Action. I developed the project on a Mac and tested it using `cargo run`, but I have not tested the downloaded Linux binaries myself.

## Project status

Version 0.2.0, written in Rust with only the standard library. I developed it in small steps, and every step is a commit in this repository.