# A film drawn on GitHub's machines

`.github/workflows/film.yml` deals a film out to many of GitHub's machines and joins what they draw. In a public repository that is free;
in a private one it uses up the minutes of the account. A free account gets 20 machines at once, and each may work for 6 hours
([limits](https://docs.github.com/en/actions/reference/limits), [prices](https://docs.github.com/en/billing/concepts/product-billing/github-actions)).

**What it may be used for.** GitHub's [terms](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features#actions)
allow its machines for making, testing and publishing the software project of the repository, and warn that too much use may be
restricted. A film that presents the project fits that; a film for a client, an event or anything else does not: draw it on your own
computers. This is how we read the terms, not legal advice.

For a film that fits and is longer than about 10 seconds this is the first choice. Measured on 23 December 2026 with `films/no-gpu`
(1080x1080, 30 frames a second): 20 machines drew 669 frames, 22 seconds of film, in 9 minutes 19 seconds from start to end.

1. The user needs a copy of this repository on their own account (Fork). In a fork, Actions must be switched on once, on its Actions page.
2. Commit the film's folder (`films/my-film`) and push it, to a branch if you like. The sound must be in the repository too for the
   film to have it. **Everything in a public repository can be seen and copied by anyone:** leave out a song or a picture that may not be
   published, draw the film without sound, and add the sound at home:
   `ffmpeg -i my-film.mp4 -i song.mp3 -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -shortest with-sound.mp4`
3. On the Actions page choose **film**, then **Run workflow**: the branch, the film's name, how many machines, the size.
   With the GitHub command line: `gh workflow run film.yml --ref my-branch -f film=my-film -f machines=20 -f size=1080x1080`
   Where `gh workflow` is refused: `gh api -X POST repos/OWNER/REPO/actions/workflows/film.yml/dispatches -f ref=my-branch -f 'inputs[film]=my-film' -f 'inputs[machines]=20'`
4. The film is at the end of the run's page, under Artifacts. If a machine failed, **Re-run failed jobs** draws only its part again.

The first job runs `check` and stops the run if anything is wrong, before the machines begin.

## When Claude works in the cloud

A cloud machine may not be allowed to reach the servers on which artifacts lie. Start the run with `draft` switched on (`-F 'inputs[draft]=true'`):
the film is then left in a draft release as well, which only those see who may write to the repository.

```bash
R=repos/OWNER/REPO; RUN=1234567890    # the number at the end of the run's address
gh api "$R/releases" --jq ".[] | select(.tag_name == \"film-$RUN\") | .id, (.assets[] | .id, .name, .size)"
gh api "$R/releases/assets/ASSET_ID" -H 'Accept: application/octet-stream' > my-film.mp4
```

Compare the size, add the sound with the command above, look at the film, and then delete the draft: `gh api -X DELETE "$R/releases/RELEASE_ID"`.
Claude's cloud machine is refused that: tell the user to delete it on the Releases page of the repository. Until then nobody else sees it.

## By hand

On machines of your own: `plan 3` prints the parts for three machines, each machine draws its own with `pieces 0-40 96-136 ...`,
then all `.mkv` files go into one folder and `join <folder> --song song.mp3` makes the film. Give `--size`, `--fps` and `--rays` the same
values everywhere.
