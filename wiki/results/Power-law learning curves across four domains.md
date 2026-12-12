---
type: result
summary: In four domains the validation loss falls as a power law in the size of the training set, with exponents between 0.07 and 0.35 for most metrics and 0.49 for the top-5 error of the image models.
rigor: empirical
provenance: published
source: "[[hestness2017deep]]"
locator: "Sections 4.1 to 4.4 and Table 1"
uses: ["[[Power-law scaling of the test loss]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

In four domains, the validation loss of state-of-the-art models falls as a [[Power-law scaling of the test loss|power law]] in the number $n$ of training examples, over the two to three orders of magnitude that the training set can be sharded across. The measured exponents are:

- **Neural machine translation**, an attention-based encoder–decoder trained on WMT'16 German–English: $\alpha \approx 0.128$ on the composite curve of the best model at each data size.
- **Language models** on the [[One Billion Word Benchmark|Billion Word benchmark]]: $\alpha \approx 0.066$ for word models, both an LSTM and a recurrent highway network, and $\alpha \approx 0.094$ for character models with stochastic gradient descent and $0.095$ with Adam.
- **Image classification**, ResNets on ImageNet: $\alpha \approx 0.309$ for top-1 error, $0.488$ for top-5 error and $0.35$ for cross-entropy.
- **Speech recognition**, Deep Speech 2 and an attention model on 11,940 hours of labelled speech: $\alpha \approx 0.299$.

Within a domain the exponent is shared across architectures: two word language models of different architecture, an LSTM and a recurrent highway network, have the same exponent, and the two speech architectures share theirs to within the reported uncertainty. It is not shared across metrics: the top-1 error, the top-5 error and the cross-entropy of the image models have exponents 0.309, 0.488 and 0.35. A change of architecture or optimizer moves the curve but not its slope.

## Method

The training set is randomly shuffled and split into shards spanning two to three orders of magnitude in steps of about a factor of two. For each shard a hyperparameter-reduced model is found by a grid search over depth, width and optimization parameters, and the best validation loss is recorded. Regularization such as weight decay is removed so that the models can overfit the shards. The validation set is fixed and disjoint from every shard. The reported validation losses are per-token, per-character or per-image averages, depending on the domain.

## Remarks

- The exponents are smaller than the $0.5$ or $1$ that earlier theory predicted for learning curves, most of them much smaller, which the paper notes as a gap between theory and its measurements.
- The paper also describes a small-data region, in which the model does no better than guessing, and an irreducible-error region, which its experiments do not reach. The power law holds in the middle region.
- The fits are to the best model found at each shard size, not to one fixed model trained on more data, so they measure the best achievable loss rather than the learning curve of a single architecture.
