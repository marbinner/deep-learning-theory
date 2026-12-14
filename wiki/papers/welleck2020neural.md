---
type: paper
title: "Neural Text Generation with Unlikelihood Training"
authors: [Sean Welleck, Ilia Kulikov, Stephen Roller, Emily Dinan, Kyunghyun Cho, Jason Weston]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1908.04319"
summary: "Argues that the likelihood objective itself overweights repeats and frequent words, and adds a penalty on the probability of chosen tokens, which gives less repetitive text than nucleus sampling or beam blocking."
review: draft
---

## What it shows

- A maximum-likelihood language model repeats and overuses frequent words, and this is not only a decoding fault: with greedy decoding, repeated n-grams make up 43% of a model's continuation where they make up 0.5% of a human's, and the model puts the next token inside the preceding 128 words 62% of the time where the text does so 49% of the time (Section 4).
- Unlikelihood training adds to each step of maximum likelihood a term that decreases as the model's probability of each *negative candidate* token decreases, weighted by a constant, with the tokens of the previous context as the candidates (Section 5.1, Equations 3–5). See [[Unlikelihood loss]].
- The gradient of the token-level objective at the softmax input differs from the likelihood gradient by a vector that depends on that constant and on the probability the model gives to the negative candidate: it raises the probability of the true token by an amount that grows with it, and lowers that of the candidate (Section 5.1, Equation 6, derived in Appendix A).
- A sequence-level objective decodes a continuation from a prefix and penalizes the token of a repeating n-gram at each step of it; fine-tuning with it, mixed with the token-level loss, reduces repetition further and needs under 1,500 updates to do so (Section 5.2, Equations 7–8).
- On Wikitext-103 with a 16-layer Transformer, token-level unlikelihood training lowers the fraction of repeated n-grams and raises the number of distinct tokens of a continuation while keeping perplexity, and the resulting model with greedy or beam search is preferred by human evaluators over the same model with nucleus sampling or beam blocking (Section 6).

## Limits

- The experiments are at word level on Wikitext-103 with one architecture, a 16-layer Transformer; the source says the method is architecture agnostic but tests only this one (Section 6).
- The choice of the negative candidates at the token level is the tokens of the previous context, so the penalty is tied to repetition and to frequent tokens and needs no supervision; the source offers no other rule and does not study which candidates work best (Section 5.1).
- The weight of the penalty, $\alpha$, is a hyper-parameter and the source states no rule for choosing it; the number of candidates follows from the candidate rule, and Section 5.1 reports the gradient only for a single candidate.
- The evidence is empirical: the source proves nothing about the trained model, and its analysis of the gradient is exact only for one step of one example with one candidate.

> [!notation]
> - $\alpha$ — the weight of the unlikelihood penalty against the likelihood term (Section 5.1, Equation (4)); the source writes it $\alpha$ too.
