---
type: result
summary: In Dark Room, Algorithm Distillation attains near-optimal in-context reinforcement learning only with multi-episode contexts of 2 to 4 episodes; contexts about one episode long show only initial signs.
rigor: empirical
provenance: published
source: "[[laskin2022incontext]]"
locator: "Section 5, Figure 7 and the paragraph on context size"
assumes: ["[[Learning histories from a source reinforcement learning algorithm]]", "[[Episodic tasks drawn from a task distribution]]", "[[Algorithm distillation]]", "[[In-context reinforcement learning without parameter updates]]", "[[Causal attention mask]]", "[[Context of a few episodes]]"]
shows: ["[[In-context improvement]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

In the source's context-size experiment on Dark Room, the transformer trained by [[Algorithm distillation]] is trained and evaluated with several context sizes. The source reports that multi-episodic contexts of $2$ to $4$ episodes are necessary to learn a near-optimal in-context reinforcement learning algorithm, and that initial signs of in-context reinforcement learning begin to emerge when the context size is roughly the length of an episode. With a context much shorter than an episode, no near-optimal in-context improvement appears.

```quote
Figure 7: Context size: AD in Dark Key-to-Door with different context sizes. In-context RL only emerges once the context size is large enough and across-episodic.
[...]
We’ve hypothesized that AD requires sufficiently long (i.e. across-episodic) contexts to in-context reinforcement learn. We test this hypothesis by training several AD variants with different context sizes on the Dark Room environment. We plot the learning curves of these different variants in Fig. 7 and find that multi-episodic contexts of 2-4 episodes are necessary to learn a near-optimal in-context RL algorithm. Initial signs of in-context RL begin to emerge when the context size is roughly the length of an episode. The reason for this is likely that the context is large enough to retrain across-episodic information – e.g., at the start of a new episode, the context will be filled with transitions from most of the previous episode.
```

## Method

Empirical. The source trains several variants of the same Algorithm Distillation setup with different context sizes on the Dark Room environment and plots their learning curves in Figure 7 (Section 5). The context is the queue of recent transitions given to the causal transformer; its length in episodes is varied while the task, architecture and training procedure are held fixed. The finding is qualitative: the source reports when near-optimal in-context learning appears across the plotted variants and does not report a threshold exact to one token or a sweep of every intermediate context size.

## Remarks

- The source's Figure 7 caption says Dark Key-to-Door while the paragraph says Dark Room; the result reports the source's statement for the Dark Room experiment and notes the caption's label.
- The finding is about the context length in episodes; it does not isolate whether the benefit comes from more transitions, from containing a complete earlier episode, or from both.
- Initialization is not reported in the context-size experiment; the regime condition [[Context of a few episodes]] records the range of context lengths varied.
