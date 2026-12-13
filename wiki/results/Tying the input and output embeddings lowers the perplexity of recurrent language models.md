---
type: result
summary: In the small and large LSTM language models of the source, and in a recurrent highway network, tying the input embedding to the output embedding lowers test perplexity on the Penn Treebank.
rigor: empirical
provenance: published
source: "[[press2017using]]"
locator: "Section 4.2, Tables 5 and 6"
assumes: ["[[Penn Treebank]]", "[[Input embedding tied to the output classifier]]"]
architectures: ["[[Recurrent networks]]"]
unreported: [regime]
review: draft
---

In the language models of the source, whose input embedding and output embedding are two matrices of the same size, tying them to one matrix lowers the word-level perplexity on the test set of the Penn Treebank. The small LSTM model of Zaremba et al. (2014) goes from 114.5 to 112.4 and its size from 4.65M to 2.65M parameters; the large model goes from 78.4 to 74.3, the large model with Bayesian dropout and weight decay from 75.2 to 73.2, both at 66M and 51M parameters, and the recurrent highway network from 68.5 to 66.0 at 32M and 24M. The training perplexity goes the other way in every tied model — from 37.8 to 48.5 for the large model, from 24.3 to 28.2 for the large model with Bayesian dropout and weight decay, and from 67.4 to 74.1 for the recurrent highway network — which the source reads as less overfitting.

```quote
Table 5: Word level perplexity (lower is better) on PTB and size (number of parameters) of models that use either dropout (baseline model) or Bayesian dropout (BD). WD – weight decay. [...] As can be seen in Tab. 5, weight tying significantly reduces perplexity on both the validation set and the test set, but not on the training set. This indicates less overfitting, as expected due to the reduction in the number of parameters.
```

## Method

The source trains each model twice, once with the input and output embeddings separate and once with them set to one matrix, on the Penn Treebank with the split and the vocabulary of Mikolov et al. (2011), and reports the word-level perplexity on the validation and the test set together with the number of parameters. The loss is the cross entropy of the output and the optimization is stochastic gradient descent; the hyperparameters, the initialization and the learning-rate schedule are those of the models the source compares against; the small model has no dropout, and the large model has three dropout layers of probability 0.65. The perplexity of the untied model and of the tied one is measured with the same configuration in every row except the parameter count, which the tying lowers by the embedding matrix; the source does not separate the effect of the fewer parameters from that of the shared matrix.

## Remarks

- The result is on the Penn Treebank, one vocabulary and one split, and on three model families: two LSTM configurations and a recurrent highway network. The source also reports the small model on text8, on BBC and on IMDB (Table 7), which this note does not cover, and it reports no transformer.
- The number of parameters falls by exactly the size of the embedding matrix, which is the part of the model the tying removes; the perplexity gain is measured at that smaller size, so the source does not separate the two effects of fewer parameters and of the shared matrix.
- The same source reports that tying is detrimental in the word2vec skip-gram model, where the tied embedding is the weakest of its three embeddings on all five similarity benchmarks, so the finding is about the recurrent language models it studies and not about every model with a softmax output.
- The source reports perplexity only. It does not measure the geometry of the tied embedding, which [[gao2019representation]] measures on models of this kind.