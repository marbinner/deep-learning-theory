---
type: paper
title: "Is Attention Interpretable?"
authors: [Sofia Serrano, Noah A. Smith]
year: 2019
venue: "Proceedings of the 57th Annual Meeting of the Association for Computational Linguistics (ACL 2019)"
arxiv: "1906.03731"
doi: 10.18653/v1/P19-1282
summary: "Tests whether attention weights rank the attention layer's inputs by importance by zeroing weights in trained text classification models, and finds attention is a noisy importance predictor that gradient-based rankings beat."
review: draft
---

## What it shows

- Frames the question as whether the importance ranking that attention weights imply — sort the input representations of the attention layer by their weight — faithfully describes why the model produced its output, testing by erasure at the attention layer itself: zero a weight, renormalize, and measure the Jensen–Shannon divergence of the output or whether the argmax flips (Section 2).
- Single-weight test: comparing the highest attention weight against a random attended item, the difference in output [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergences]] after zeroing each is positive the vast majority of the time, though many positive differences are close to zero even for large attention gaps (Section 4.1).
- Zeroing the highest attention weight (and renormalizing) rarely flips the decision: in the vast majority of test instances, erasing the highest weight does not change the classification (Table 2, Section 4.2).
- Multi-weight test: erasing representations from the top of a ranking down until the decision flips, the descending-attention ranking flips faster than random but "clearly falls short" of the gradient and gradient-times-attention rankings; for ten of sixteen models with encoders the gradient ranking found a smaller decision-flipping set for over 50% of instances, and for every encoder model the gradient ranking flipped faster at least 1.6 times as often as the attention ranking (Section 5.4).
- Decision flips often occur late: in many cases flipping the decision requires digging deep into the small attention weights, and for models with recurrent encoders the fraction of items that must be removed before a flip is large even on sequences of hundreds of tokens (Sections 5.5, 5.6).
- The contextualization scope matters: models with bidirectional recurrent encoders keep their decision far longer under erasure than convolutional or encoderless models, which the paper reads as evidence that the recurrent encoder redistributes the classification signal across many contextualized representations, so "attention weights for a contextualized representation do not necessarily map neatly back to the original tokens" (Section 5.6).
- The paper's conclusion: attention is a noisy predictor of the importance of the layer's inputs — "while attention noisily predicts input components' overall importance to a model, it is by no means a fail-safe indicator" (Abstract); "as an importance ranking, it fails to explain model decisions" (Section 8).

## Limits

- The tests are grounded in text classification with five or ten output classes, where a decision flip is a coarse but usable signal; the paper says decision flips are likely too coarse for tasks with a much larger output space such as language modelling or translation (Section 6).
- Importance is defined strictly through the argmax of the output; an alternative definition tied to any output class is left untested (Section 6).
- Only final attention layers are evaluated, and the architectures tested are the hierarchical attention network, the feed-forward attention network and their encoderless variants; multi-head and scaled dot-product attention and self-attention are named as variants that "could have different interpretability properties" (Section 6).
- The alternative rankings (gradient, gradient-times-attention) are not claimed to be gold standards; the paper's own gold standard — the minimal decision-flipping set — is not found by any ranking it tries (Section 5.2).