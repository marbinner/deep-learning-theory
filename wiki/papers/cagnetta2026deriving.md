---
type: paper
title: "Deriving neural scaling laws from the statistics of natural language"
authors: [Francesco Cagnetta, Allan Raventós, Surya Ganguli, Matthieu Wyart]
year: 2026
venue: "arXiv preprint"
arxiv: "2602.07488"
doi:
summary: "Derives the exponent of the loss of a language model in the amount of training text from two measured power laws of the text, and compares it with small transformers on TinyStories and WikiText."
review: draft
---

## What it shows

- **Equation (8), derivation in Appendix A**: the excess loss falls as $n^{-\gamma/(2\beta)}$ in the number $n$ of training tokens, if the entropy of the next token approaches its limit as $k^{-\gamma}$ in the length $k$ of the context and the correlation between two tokens falls as $k^{-\beta}$ in their distance. The derivation assumes that a model uses a distance as soon as its correlation shows above the sampling noise, and then learns it fast ([[The dataset exponent of a language model is the entropy-decay exponent over twice the correlation-decay exponent]]).
- **Section 4**: for transformers in the style of GPT-2 the predicted exponents 0.185 (TinyStories) and 0.141 (WikiText) agree with the measured ones within the errors, for most ranges of the fit. The curves of single context lengths fall on one curve after rescaling ([[The dataset exponents of small transformers on TinyStories and WikiText match the prediction from text statistics]]).
- **Section 5**: within the horizon the loss falls faster than the predicted power, as the derivation needs. This was measured for one transformer on TinyStories and contexts of up to 12 tokens.

> [!notation]
> - $\gamma$ — the exponent with which the entropy of the next token falls with the length of the context.
> - $\beta$ — the exponent with which the correlation between two tokens falls with their distance.

## Limits

- The derivation is an argument about scales and not a proof. Its assumption on fast learning depends on the architecture, and the paper expects it to fail for shallow networks and kernel methods.
- The exponent $\gamma$ is measured with trained language models, because the entropies cannot be counted.
- The horizon reached in the experiments is a few tens of tokens. The paper leaves open whether the picture holds at the size of current language models.
- The law is in the amount of data. The paper derives nothing on training time or on the number of parameters.
