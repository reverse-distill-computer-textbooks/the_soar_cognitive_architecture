# Start here

An independent companion to John E. Laird’s [*The Soar Cognitive Architecture*](https://mitpress.mit.edu/9780262122962/the-soar-cognitive-architecture/), MIT Press, 2012, hardcover ISBN 9780262122962. All numbered table-of-contents sections and identifiable body subsections follow the [published edition](https://www.scribd.com/document/264059670/The-Soar-Cognitive-Architecture-The-MIT-Press-2012-John-E-Laird); descriptive titles and examples are original. This guide describes the edition, not all features of later Soar releases.

## Read decisions as traces

Follow one decision from what the agent knows, through which operators it proposes and prefers, to what it commits. Then ask what happens when those preferences do not settle a choice. Separate the architecture's rules from the knowledge supplied for an individual task.

![A state gives rise to competing operators, and an impasse can trigger a substate](../assets/operator-choice.svg)

## Architecture lab

The **bounded decision trace** asks the same memory question with and without an episode-specific cue. It is a teaching example, not the Soar engine or a cognitive measurement.

- [Python implementation](../labs/memory_cues.py)
- [Rust implementation](../labs/memory_cues.rs)
- [Lab instructions](../labs/README.md)
