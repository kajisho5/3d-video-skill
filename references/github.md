# A film drawn on GitHub's machines

`.github/workflows/film.yml` deals a film out to many of GitHub's machines and joins what they draw. In a public repository that is free;
in a private one it uses up the minutes of the account. A free account gets 20 machines at once, and each may work for 6 hours
([limits](https://docs.github.com/en/actions/reference/limits), [prices](https://docs.github.com/en/billing/concepts/product-billing/github-actions)).

1. The user needs a copy of this repository on their own account (Fork). In a fork, Actions must be switched on once, on its Actions page.
2. Commit the film's folder (`films/my-film`) and push it, to a branch if you like. The sound must be in the repository too for the
   film to have it. **Everything in a public repository can be seen and copied by anyone:** leave out a song or a picture that may not be
   published, draw the film without sound, and add the sound at home:
   `ffmpeg -i my-film.mp4 -i song.mp3 -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -shortest with-sound.mp4`
3. On the Actions page choose **film**, then **Run workflow**: the branch, the film's name, how many machines, the size.
   With the GitHub command line: `gh workflow run film.yml --ref my-branch -f film=my-film -f machines=10 -f size=1080x1080`
4. The film is at the end of the run's page, under Artifacts. If a machine failed, **Re-run failed jobs** draws only its part again.

The first job runs `check` and stops the run if anything is wrong, before the machines begin.

By hand, on machines of your own: `plan 3` prints the parts for three machines, each machine draws its own with `pieces 0-40 96-136 ...`,
then all `.mkv` files go into one folder and `join <folder> --song song.mp3` makes the film. Give `--size`, `--fps` and `--rays` the same
values everywhere.
