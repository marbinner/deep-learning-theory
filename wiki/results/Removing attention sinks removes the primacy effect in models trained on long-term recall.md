---
type: result
summary: Disrupting attention-sink attention heads removes the primacy effect and lowers recall on long-term memory demand tasks, while leaving recency-dominated running span accuracy largely unchanged.
rigor: empirical
provenance: published
source: "[[salvatore2025lost]]"
locator: "Section 3.3, Figure 5"
assumes: ["[[Free recall and running span memory tasks]]", "[[Models are trained from scratch from random initializations]]"]
unreported: [objective, algorithm]
about: ["[[Lost in the middle]]", "[[Attention sinks]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In models trained from scratch on the [[Free recall and running span memory tasks|free recall and running span memory tasks]], attention heads whose average attention on the first token exceeds the threshold $\varepsilon=0.8$ are identified as attention sinks. Applying dropout to the attention layers that contain them removes the primacy effect and lowers recall most at the first position and across the whole list on free recall, with a significant drop on the combined task and a complete loss of the U-shape for GPT-2 Small and Large. The same intervention has a much smaller, statistically non-significant effect on the running span task. In the masked sequence completion variant, the disruption significantly affects the uniform-sampling and combined conditions for GPT-2 models but not the recency-sampling condition. The authors conclude that attention sinks selectively support tasks with long-term retrieval demands and are a mechanism behind primacy.

```quote
Overall, we show that attention sinks removal selectively influences the performance of tasks with long-term information retrieval demands (the free recall task and the combined task) but not tasks with short-term information retrieval demands (the running span task), as shown in Figure 5G, and that removing attention sinks also removes the primacy effect. These findings provide a link between the lost-in-the-middle behavior and the underlying attention mechanisms.
```

> [!notation]
> - $\varepsilon$ — the threshold on the mean attention on the first token above which an attention head is counted as an attention sink; the source uses 0.8.
> - $h$ — the index of an attention head.
> - $T$ — the length of the input sequence.

## Method

Each attention head $h$ in layer $l$ has an importance score at the $k$-th token equal to the average attention that token receives across all tokens from position $k$ to the end of the sequence of length $T$. Heads with score above $\varepsilon=0.8$ on the first token are counted as sinks, and the intervention applies dropout to entire attention layers identified as exhibiting sink behavior. The models are GPT-2 Small, GPT-2 Large and Llama-3.2 1B trained on free recall, running span and combined tasks; significance is tested with paired t-tests on aligned inputs.

## Remarks

The intervention ablates whole attention layers chosen by a threshold rather than editing a single circuit, and the paper notes that the larger Llama model shows a significant drop only near the beginning on the combined task. The result is evidence for attention sinks as a mechanism of primacy in the paper's alternative account; it does not test the conjecture's positional-attention-bias mechanism on multi-document question answering and so has no support or contradiction relation to the conjecture.
