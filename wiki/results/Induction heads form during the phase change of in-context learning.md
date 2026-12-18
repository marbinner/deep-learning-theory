---
type: result
summary: "In decoder-only transformers trained on text, the in-context learning score jumps from below 0.15 to about 0.4 nats in a narrow early-training window where induction heads form and the loss bumps; the one-layer model forms neither."
rigor: empirical
provenance: published
source: "[[olsson2022induction]]"
locator: "Argument 1; Model Details, Small models"
about: ["[[Induction heads]]", "[[In-context learning]]", "[[In-context learning in pretrained language models]]"]
assumes: ["[[Filtered web-text corpus]]", "[[Autoregressive next-token prediction]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

The phase change appears at roughly 2.5 to 5 billion tokens in the models of the paper's Argument 1, which the paper says the pattern holds for across architectures and sizes, and at approximately 1 to 3 billion tokens in the small models the paper describes under Model Details. During it, the [[In-context learning score|in-context learning score]] of a decoder-only transformer develops abruptly and is then roughly constant for the rest of training: before the window there is less than 0.15 nats of in-context learning, after it roughly 0.4 nats. During exactly this window, heads that score as [[Induction head|induction heads]] form, the training loss shows a bump, and the model's trajectory changes abruptly in the space of per-token losses. The exception is the one-layer model, where induction heads never form and in-context learning never substantially develops.

```quote
Our first observation is that if we measure in-context learning for transformer models over the course of training (defined as the 50th token loss minus the 500th token loss as described in Key Concepts), it develops abruptly in a narrow window early in training (roughly 2.5 to 5 billion tokens) and then is constant for the rest of training [...] Before this window there is less than 0.15 nats of in-context learning, after it there is roughly 0.4 nats, an amount that remains constant for the rest of training and is also constant across many different model sizes (except for the one layer model where not much in-context learning ever forms). [...] The exception is the one-layer model, where induction heads never form – just as in-context learning never substantially develops for the one-layer model. [...] Collectively these results suggest that some important transition is happening during the 2.5e9 to 5e9 token window early in training (for large models this is maybe 1-2% of the way through training). We call this transition "the phase change" [...] We observe a "phase change" phenomenon that appears at approximately 1-3 billion tokens in the small models.
```

## Method

Empirical. [[olsson2022induction]] measure the in-context learning score and a prefix-matching score for every head of 34 decoder-only transformers in four series (1- to 6-layer attention-only models, 1- to 6-layer models with MLPs, full-scale models from 4 layers and 13M parameters up to 40 layers and 13B parameters, and models with a smeared-key architecture), over saved snapshots of one run of training per model. The paper reports more than 50,000 attention-head ablations in all, run only on the small models; the table shows an excerpt of them. The in-context learning score is the loss of the 500th token in the context minus the average loss of the 50th token in the context, averaged over dataset examples, of a length-512 context; inside Argument 1 the paper states the same quantity the other way round, as the 50th token loss minus the 500th token loss. The prefix-matching score is computed on a sequence of $25$ random tokens, excluding the most and least common tokens, repeated four times and prepended with a start-of-sequence token: it averages the attention-pattern entries that attend from a given token back to the tokens that preceded the same token in earlier repeats. A head is an induction head when it shows prefix matching and copying together; the copying score measures how much the head raises the logit of the token it attends to.

## Remarks

- The evidence is correlational: the co-occurrence of the score jump and of induction-head formation is an observation, not a demonstration that the heads cause the jump. The paper says so, and presents the observation as its first of six arguments.
- The window does not appear to the paper to correspond to a scheduled change in the learning rate or the weight decay; the paper notes that the only hyperparameter change inside the range of the phase change is the learning-rate warm-up, which ramps up over the first 1.5 billion tokens. Small models trained on a different dataset (internet books only) show the phase change in the same way.
- The result says that induction heads and in-context learning co-occur and that neither forms in the one-layer model the paper measured; it does not by itself say that induction heads are the mechanism behind the in-context learning.
- On [[In-context learning in pretrained language models]]: in the setting the paper studied — 34 decoder-only transformers, the small and smeared-key models trained on a corpus of filtered Common Crawl data and internet books with several smaller distributions including about 10% Python code, and the full-scale series up to 13B trained on an improved version of roughly the same distribution — this is part of what is known about the induction-head account: the jump in the in-context learning score co-occurs with induction-head formation across dozens of such models; the paper's ablations run only on the small models and its evidence for the large ones stays correlational, which is the ablation-at-scale gap the problem names.
