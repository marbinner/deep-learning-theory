---
type: result
summary: "The two papers that report solving a hard-exploration task with intermediate structure report neither an attempt count nor a curriculum: one reports the proportion of runs that discovered a successful trajectory, the other a reward curve."
rigor: empirical
provenance: published
source: "[[ecoffet2021first]]"
locator: "A hard-exploration robotics environment and Evaluation"
unreported: [data, target, architecture, initialization, objective, regime]
about: ["[[Learning from a sparse success signal]]"]
review: draft
---

In the sparse-reward pick-and-place experiment of [[ecoffet2021first]], the reported metric is the proportion of runs that discovered a successful trajectory — 99% of 200 runs for Go-Explore; in the ATARI game Montezuma's Revenge of [[kulkarni2016hierarchical]], the reported quantity is the reward per episode reached in joint training, around +400. Neither paper reports an attempt count. The words "curriculum" and "intermediate task" do not occur in either text (arXiv and published) of [[kulkarni2016hierarchical]], and do not occur in the Nature text of [[ecoffet2021first]]; "intermediate" occurs in that Nature text twice, of the DTSIL variant following "a trajectory of intermediate sub-goals towards a particular goal cell" and of a trajectory's parts, and the arXiv preprint of the same work (1901.10995) describes robustification as treating the expert trajectory "as a curriculum for the agent". Neither source reads its own structure as a set of intermediate tasks that reduce the number of attempts: the hub's question — which intermediate tasks reduce the total number of attempts — is not one either source raises, and the reading of h-DQN's goals and Go-Explore's cells as intermediate tasks is this wiki's, not the sources'.

```quote
The exploration phase for robotics was evaluated across 50 runs per target shelf, for a total of 200 runs. The reported metric is the proportion of runs that discovered a successful trajectory. [...] Out of 200 runs (50 per target shelf), 2 runs did not succeed after running for over 3 billion frames (whereas all other runs succeeded in fewer than 2 billion) and were thus considered unsuccessful (one for the bottom left shelf and the other for the bottom right shelf), resulting in a 99% overall success rate.
```

## Method

The source of the first sentence is the Evaluation section of [[ecoffet2021first]], which reports the metric and the 200-run experiment; the second is the Results section of [[kulkarni2016hierarchical]], which reports the joint-training reward curves and the goal statistics. Both papers report experiments only. The word search behind this note: "curriculum" and "intermediate" do not occur in either text (arXiv and published) of [[kulkarni2016hierarchical]]; in the Nature text of [[ecoffet2021first]] "curriculum" does not occur and "intermediate" occurs twice, once of the DTSIL variant's sub-goals and once of a trajectory's parts; the arXiv preprint of the same work, 1901.10995, describes robustification as treating the expert trajectory as a curriculum for the agent.

## Remarks

- This note records what the two sources report and do not report: the two papers that report solving a sparse-reward task with intermediate structure report a proportion of successful runs and a reward curve, not an attempt count, and neither calls its structure a curriculum.
- The claim is about the absence of a measurement in these two papers, not about the field: the survey [[narvekar2020curriculum]] lists [[Training stops at a performance threshold]] — time to threshold — as one of the four metrics of curriculum evaluation, and no paper this page cites applies it to a sparse-reward success signal. This note's result does not rest on that metric, so the assumption is not named in `assumes`; the link is here because the note invokes the metric only to say it is not applied.