---
type: result
summary: In three of the same four domains, the model size that best fits each shard grows sublinearly with the training set, as a power law with an exponent between 0.57 and 0.92.
rigor: empirical
provenance: published
source: "[[hestness2017deep]]"
locator: "Sections 4.2 to 4.4 and Table 1"
uses: ["[[Power-law scaling of the test loss]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

In three of the four domains of [[Power-law learning curves across four domains]] — word, character and image, but not speech, whose grid of model sizes was too coarse — the model size that best fits the validation set at each shard size grows as a [[Power-law scaling of the test loss|power law]] in the number $n$ of training examples, with an exponent below one:

- **Word language models:** the best-fit two-layer LSTM and depth-5 recurrent highway network grow with exponent $0.69$, and the four-layer LSTM with $0.78$.
- **Character language models:** exponent $0.78$ with stochastic gradient descent and $0.92$ with Adam.
- **Image classification:** the best-fit ResNets grow with exponent $0.573$.

The paper reports no meaningful exponent for speech recognition, where the grid of model sizes was too coarse.

## Method

The model size is varied by changing the number of units in every layer, or for ResNets by changing the depth and scaling the number of convolution filters. For each shard, the model reported is the one with the lowest validation loss among the candidates searched, so the exponent describes the size of the best model as a function of the data, not the size needed to reach a fixed loss.

## Remarks

- The result is the empirical counterpart of the question of how much data a model of a given size needs. [[kaplan2020scaling]] reach a similar conclusion for language models from the fit of their joint law: the dataset size may grow sublinearly in the model size while overfitting is avoided.
- The exponents are for the best model found by a search at each shard size, and the paper says the search becomes harder at the largest sizes, so the trend may underestimate the size that would be optimal with an exhaustive search.
