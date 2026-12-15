---
type: result
summary: In four domains the validation error falls as a power law in the size of the training set, with exponents between 0.07 and 0.35 for most metrics and 0.49 for the top-5 error of the image models.
rigor: empirical
provenance: published
source: "[[hestness2017deep]]"
locator: "Sections 4.1 to 4.4 and Table 1"
assumes: ["[[WMT16 German-English]]", "[[One Billion Word Benchmark]]", "[[ImageNet]]", "[[11,940 hours of labelled speech]]", "[[Cross-entropy loss]]", "[[CTC loss]]", "[[No weight regularization]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Nesterov momentum]]"]
uses: ["[[Power-law scaling of the test loss]]"]
architectures: ["[[Recurrent networks]]", "[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Neural scaling laws]]"]
review: draft
---

In four domains, the validation error of state-of-the-art models falls as a [[Power-law scaling of the test loss|power law]] in the number $n$ of training examples, over the two to three orders of magnitude that the training set can be sharded across. The measured exponents are:

- **Neural machine translation**, an attention-based encoder–decoder trained on WMT'16 German–English: $\alpha \approx 0.128$ on the composite curve of the best model at each data size.
- **Language models** on the [[One Billion Word Benchmark|Billion Word benchmark]]: $\alpha \approx 0.066$ for word models, both an LSTM and a recurrent highway network (the text gives the exponent as $-0.0656 \pm 1\%$ for both, while Table 1 lists $0.070$ for the recurrent highway network), and $\alpha \approx 0.094$ for character models with stochastic gradient descent and $0.095$ with Adam.
- **Image classification**, ResNets on ImageNet: $\alpha \approx 0.309$ for top-1 error, $0.488$ for top-5 error and $0.35$ for cross-entropy.
- **Speech recognition**, Deep Speech 2 and an attention model on 11,940 hours of labelled speech: $\alpha \approx 0.299$ (the text gives the exponent as $-0.299 \pm 0.7\%$ for both, while Table 1 lists $0.299$ for Deep Speech 2 and $0.296$ for the attention model).

Within a domain the paper reports the exponent as shared across architectures: two word language models of different architecture, an LSTM and a recurrent highway network, have almost the same exponent, and the text reports the same exponent for the two speech architectures (Table 1 lists 0.296 for the attention model). It is not shared across metrics: the top-1 error, the top-5 error and the cross-entropy of the image models have exponents 0.309, 0.488 and 0.35. A change of architecture or optimizer moves the curve but does not appear to change its slope.

```quote
Our results show that power-law learning curves exist across all tested domains. [...] Improved model architectures and optimizers can improve the power-law intercept, but not the exponent; models for a single domain show the same learning curve steepness. [...] The best-fit results form a longer power-law region. We find that $\beta_{g}$ is even smaller than the single-model learning curves; if we project forward, $\beta_{g}$ would be approximately $-0.128$. [...] First, the loss scaling relationships are smooth power-law functions of the data set size with almost exactly the same exponents: $\beta_{g}=-0.0656\pm 1\%$. [...] As with word LMs, generalization improves on a power-law as training data size increases, though the exponent is $\beta_{g}=-0.0936$ for the SGD optimizer and $\beta_{g}=-0.0954$ for the Adam optimizer. [...] The top-1 classification error exponent is $\beta_{g}=-0.309$. On the other hand, the exponent for top-5 classification error is $\beta_{g}=-0.488$. [...] The validation cross-entropy exponent is $\beta_{g}=-0.35$ [...] Figure 5 (left) shows that both DS2 and attention based speech models experience the same power-law learning curve improvements. Although these models have significantly different encoders and decoders, they see the same relative improvements in character error rate as training set size increases with $\beta_{g}=-0.299\pm 0.7\%$.
```

## Method

The training set is randomly shuffled and split into shards spanning two to three orders of magnitude in steps of about a factor of two. For each shard a hyperparameter-reduced model is found by a grid search (a stochastic Monte Carlo grid search for larger shards) over depth and width and, in most cases, over optimization parameters, and the best validation loss is recorded. Regularization such as weight decay is removed so that the models can overfit the shards (the translation models keep a dropout rate of 0.2, though the paper found similar exponents without dropout). The validation set is fixed and disjoint from every shard. The reported validation losses are sums or unweighted averages over distance metrics measuring the error per model-predicted output (per-token, per-character or per-image), depending on the domain.

## Remarks

- The exponents are smaller than the $0.5$ or $1$ that earlier theory predicted for learning curves, most of them much smaller, which the paper notes as a gap between theory and its measurements.
- The paper also describes a small-data region, in which the model does no better than guessing, and an irreducible-error region, which its experiments do not reach for real applications (though it says it has tested that this lower bound exists for toy problems). The power law holds in the middle region.
- The exponents reported in Table 1 are fits to the best model found by the search at each shard size (the paper also reports learning curves of fixed-size translation models in Section 4.1), not to one fixed model trained on more data, so they measure the error of the best model found by the search rather than the learning curve of a single fixed model.
