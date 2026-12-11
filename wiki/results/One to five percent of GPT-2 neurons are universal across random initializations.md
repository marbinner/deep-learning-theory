---
type: result
summary: "Across five seeds of GPT-2 small, GPT-2 medium and Pythia-160M, between 1% and 5% of neurons are universal: their activations correlate with those of a neuron of every other model over 100 million tokens."
rigor: empirical
provenance: published
source: "[[gurnee2024universal]]"
locator: "Section 4.1, Equations (2) and (3), Figure 2"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Pretraining on OpenWebText and the Pile]]", "[[Independent random initializations]]"]
quantity: ["[[Excess correlation]]"]
uses: []
models: []
architectures: ["[[Transformers]]"]
unreported: [algorithm, regime]
about: ["[[Universality in interpretability]]"]
review: draft
---

For GPT-2 small, GPT-2 medium and Pythia-160M, each trained from five independent random initializations, the paper computes the [[excess correlation]] of every neuron with the neurons of the other four models over 100 million tokens of the Pile test set, and counts a neuron as universal when the excess correlation is above $0.5$. Between 1 and 5 percent of neurons are universal:

- in GPT-2 medium, $1.23\%$ of neurons, and $1253$ of the $98\,304$ neurons of one model have an excess correlation above $0.5$;
- in Pythia-160M, $1.26\%$ of neurons;
- in GPT-2 small, $4.16\%$ of neurons, far more than in the other two models.

The maximum correlation of a neuron with another model varies little across the four other models: the mean difference between its largest and its smallest maximum correlation is $0.049$ over all neurons and $0.105$ over the universal ones. The paper also finds that a neuron's most correlated partner is concentrated in particular pairs of layers, which it reads as evidence that neurons perform depth-specific computations.

```quote
While there is no principled threshold at which a neuron should be deemed universal, only 1253 out of the 98304 neurons in GPT2-medium-a have an excess correlation greater than 0.5. [...] A rather surprising finding is that while the percentage of universal neurons ($\varrho_{i}>0.5$) within GPT2-medium and Pythia-160M are quite consistent (1.23% and 1.26% respectively), the number in GPT2-small-a is far higher at 4.16%.
```

## Method

The models are five seeds each of GPT-2 small and GPT-2 medium, replications trained by Karamcheti et al., and of Pythia-160M. Neuron activations are computed over a 100-million-token subset of the Pile test set, tokenized to a context length of 512 tokens, over all tokens that are not padding, beginning-of-sequence or new-line tokens. For every neuron of one model, the Pearson correlation of its activations with those of every neuron of each other model is computed with a streaming algorithm, and the baseline is the same computation against the other model's layer multiplied by a random Gaussian matrix. The excess correlation is the mean over the four other models of the maximum correlation minus the mean of the maximum baseline correlation; the threshold of $0.5$ is the paper's and is not derived.

## Remarks

- Within each family the models differ only in their initialization: they share the architecture, the data and the training procedure, so the measurement is of initialization universality, which the paper calls the smallest change and a bound on what larger changes allow ([[gurnee2024universal]], Section 3.1).
- The paper does not report an optimizer for these runs, so the algorithm is recorded as unreported. The training data is named in its Table 1 and is the condition [[Pretraining on OpenWebText and the Pile]]. The finding is not about a regime, and the sizes of the models are in its text.
- Only the neuron basis is compared; the paper says that individual neurons are often polysemantic and that an overcomplete dictionary basis would be the better object for the same experiment ([[gurnee2024universal]], Section 7).