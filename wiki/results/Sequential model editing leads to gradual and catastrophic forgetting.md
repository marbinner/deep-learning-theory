---
type: result
summary: When ROME or MEMIT edits GPT-2 XL or GPT-J one fact at a time, the model first forgets edited facts and downstream ability gradually, then abruptly at an inflection point where a further edit can cripple it.
rigor: empirical
provenance: published
source: "[[gupta2024model]]"
locator: "Abstract and Sections 3.2 to 3.4, 4"
assumes: ["[[CounterFact]]", "[[Rank-one model editing]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
shows: ["[[Forgetting under sequential model editing]]"]
review: draft
---

When [[rank-one model editing|ROME]] edits GPT-J (6B) sequentially with facts from CounterFact, its efficacy stays near 100% until an inflection point that can come as early as 100 edits or as late as 1,000, while its neighbourhood accuracy declines from the start. Previously edited facts are forgotten gradually and then in a catastrophic jump at the inflection point, and performance on four GLUE tasks declines in the same two phases.

[[MEMIT]], applied one fact at a time, has a longer gradual phase, about 1,400 edits in the run reported, and forgets fewer previously edited facts than ROME, but it also reaches catastrophic forgetting. For both methods the distance between the edited layer's weights and its original weights grows gradually and then spikes at the inflection point. The paper reports that a single disabling edit, applied first, is enough to cripple ROME, while the fact that disables MEMIT after a sequence does not cripple it when edited first.

```quote
We find that as a model is edited sequentially with multiple facts, it continually becomes less editable, forgets previously edited facts and loses the ability to perform downstream tasks. For ROME and MEMIT, this "forgetting" happens in two phases - an initial gradual but progressive forgetting phase followed by an abrupt or catastrophic forgetting.
```

## Method

The authors edit GPT-J (6B) and GPT-2 XL (1.5B) with ROME, MEND and constrained fine-tuning on random subsets of 1,000 CounterFact examples, and GPT-J with MEMIT on a random subset of 2,000, with no subject edited twice. They measure efficacy, paraphrase and neighbourhood scores after each edit, the fraction of previously edited facts that are forgotten, the F1 on balanced 200-example subsets of SST2, MRPC, NLI and linguistic acceptability, and the normalized L2 distance between the edited layer's weights and the original weights. MEMIT is applied one fact at a time, not in batches.

## Remarks

The paper's experiments are at 1.5B and 6B parameters and it says larger models may behave differently; it leaves batched editing and combinations of batches to future work. It does not propose a method that avoids the forgetting. The result is about sequential editing, so it does not contradict [[meng2023mass]], which applies one batch of edits to an unedited model.
