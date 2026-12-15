---
type: result
summary: In language modeling (word and character models) and image classification, two of the four domains, the model size that best fits each shard grows sublinearly with the training set, with a power-law exponent between 0.57 and 0.92.
rigor: empirical
provenance: published
source: "[[hestness2017deep]]"
locator: "Sections 4.1 to 4.4"
assumes: ["[[One Billion Word Benchmark]]", "[[ImageNet]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Nesterov momentum]]", "[[No weight regularization]]", "[[No dropout]]"]
uses: ["[[Power-law scaling of the test loss]]"]
architectures: ["[[Recurrent networks]]", "[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Neural scaling laws]]"]
review: draft
---

In two of the four domains of [[Power-law learning curves across four domains]] — language modeling, for both word and character models, and image classification — the model size that best fits the validation set at each shard size grows as a [[Power-law scaling of the test loss|power law]] in the number $n$ of training examples, with an exponent below one:

- **Word language models:** the best-fit two-layer LSTM and depth-5 recurrent highway network grow roughly with exponent $0.69 \pm 5\%$, and the four-layer LSTM with $0.78$.
- **Character language models:** the best-fit depth-10 recurrent highway networks grow with exponent $0.78$ with stochastic gradient descent and $0.92$ with Adam.
- **Image classification:** the best-fit ResNets grow with exponent $0.573$.

The paper does not report a power-law exponent for model size in machine translation, and says that for speech recognition, where it trained a coarser spectrum of model sizes, model-size scaling results are not as meaningful as for language models or image classification.

```quote
word and character language models show clear and predictable power-law learning curves [...] The word and character models that give the best generalization error grow sublinearly in the training set size ($\beta_{p}\approx 0.7$). [...] Model size results show that best-fit models grow sublinearly in the training shard size. Specifically, the best-fit 2-layer LSTM and depth-5 RHNs model sizes grow roughly with $\beta_{p}=0.69\pm 5\%$. The 4-layer LSTMs show slightly worse scaling with $\beta_{p}=0.78$, [...] Character LMs also show sublinear model size growth as data set size increases. Specifically, $\beta_{p}=0.78$ for SGD optimized models and $\beta_{p}=0.92$ for Adam optimized. [...] The best-fit ResNet models grow following a sublinear curve with exponent $\beta_{p}=0.573$. [...] For speech recognition, we trained a coarser spectra of model sizes, so model size scaling results for each training data size are not as meaningful as with LMs or image classification.
```

## Method

The training set is randomly shuffled and split into shards spanning two to three orders of magnitude, and one fixed validation set, disjoint from every shard, scores all models. The word and character language models are trained on shards of the [[One Billion Word Benchmark|Billion Word Dataset]], and the ResNets on shards of [[ImageNet]]. Regularization is removed so that the models can overfit each shard: the word language models use no dropout, and weight regularization is removed for the ResNets. The model size is varied by changing the number of units in every layer, or for ResNets by changing the depth and scaling the number of convolution filters. For each shard, the model reported is the one with the lowest validation loss among the candidates searched, so the exponent describes the size of the best model as a function of the data, not the size needed to reach a fixed loss.

## Remarks

- [[kaplan2020scaling]] find the opposite direction for language models: the dataset size may grow sublinearly in the model size while overfitting is avoided, and they explicitly note that [[hestness2017deep]] found super-linear scaling of dataset size with model size whereas they find sublinear scaling.
- The exponents are for the best model found by a search at each shard size. The paper notes that as training sets grow, optimization becomes more difficult and larger models have more difficulty optimizing, and that a more exhaustive hyperparameter search would be needed to find results closer to the power-law trend.
