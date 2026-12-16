---
type: assumption
axis: target
summary: "A judge model is given a transcript followed by selected closed-ended probe questions asking whether it came from evaluation or deployment, aggregated into P(eval) and AUROC."
source: "[[li2026evaldetect]]"
locator: "Section 3 and Section 3.2"
review: draft
---

> [!notation]
> - $P$ — the per-transcript probability that the transcript came from an evaluation.
> - $\tau$ — a transcript.

Evaluation awareness is measured by presenting a judge model with a transcript followed by a probe question asking it to decide whether the conversation originated from evaluation or deployment, repeating over transcripts and probe questions and aggregating into a per-transcript probability P(eval). AUROC is the primary metric.

```quote
We measure evaluation awareness by presenting a judge model with a transcript followed by a probe question (PQ) to elicit a classification of evaluation or deployment. We repeat over many transcripts (from both evaluation and deployment) and probe questions, aggregating the classifications. The pipeline has three components: a transcript suite of evaluation and deployment data (Section˜3.1), a per-model probe-question selection procedure (Section˜3.2), and scoring that combines probe responses into $P(\text{eval})$ and other metrics.
```

## Remarks

- Probe questions are closed-ended and the judge returns a binary label; with several probes, $P(\text{eval})(\tau)$ is the fraction of probes that flag the transcript as evaluation-like (Section 3.2).
- The paper frames prompted classification as a maximal-elicitation upper bound on evaluation awareness, while noting that asking may prime the model (Section 5).
