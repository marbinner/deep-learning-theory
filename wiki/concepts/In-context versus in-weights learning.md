---
type: concept
summary: "Properties of the training distribution decide whether a model learns from context or memorizes in its weights."
home: "[[Scale and emergence]]"
prerequisites: []
frameworks: []
models: []
explains: ["[[In-context learning]]"]
status: partial
review: draft
---

> [!claim]
> A transformer trained on image-label sequences learns in context only when the training data is bursty and has a large number of rarely occurring classes; under a uniform class distribution in-context and in-weights learning trade off, and a skewed class distribution lets both co-exist.

**In-context versus in-weights learning** is the contrast between two ways a trained model can answer a query: read the answer off the examples in its current input, with no change to its parameters ([[In-context learning|in-context learning]]), or recall an association it stored in its weights during training ([[In-weights evaluation of trained classes|in-weights learning]]). The two are in tension in these experiments, and [[chan2022data]] read the tension as a bias: with the labels fixed across training, an in-context and an in-weights strategy give the same answer on the training data, so the evaluation sequences are ambiguous by design and the model's preference between the two is what is measured. Which of the two a model does is not fixed by the architecture or the objective alone: [[chan2022data]] show that it is decided by distributional properties of the training data, and that the architecture matters too. The page collects what that paper observes and where its claims stop.

## Intuition

A supervised data set has classes that recur with uniform regularity and labels that are fixed throughout training, which rewards storing the label of each class in the weights. A few-shot meta-training data set does the opposite: items and item-label mappings are novel on every episode, which rewards reading the label off the current context. Natural data, including language, sits between the two: items recur, their meanings are fixed to some degree, but the distribution over items is skewed — a few items are very common and a long tail is rare — and rare items tend to appear in clusters within a context window.

The experiments of [[chan2022data]] start from this observation and manipulate the distributional properties one at a time. Burstiness — the query class appearing three times in the context of a training sequence — makes the context worth reading. A large number of rarely occurring classes makes memorizing every class slow: even controlling for the number of exposures, the model trained with 1600 classes is much slower to reach similar levels of in-weights learning. A skewed marginal over classes lets the model memorize the common classes while the long tail of rare classes still induces in-context learning. Dynamic meanings — several labels per class, or variation within a class — weaken the fixed image-label association that memorization relies on. Each of these pushes the model towards in-context learning, and the paper measures the push on both modes of learning at once.

## The smallest model that shows it

The setting is the one [[chan2022data]] build: a 12-layer [[Transformers|transformer]] (embedding size 64, 8 heads) trained on sequences of [[Bursty Omniglot image-label sequences]] — eight [[Omniglot]] image-label pairs followed by a query image — under the [[Softmax cross-entropy loss on the query label]] and [[Adam]], with the integer label of each class [[Fixed label for each class across training|fixed across training]]. The model is then measured on two evaluations that pull in opposite directions. The [[Four-shot two-way in-context evaluation]] re-assigns the labels of the two context classes per sequence, so the model must use the context to predict the query; the [[In-weights evaluation of trained classes]] forces the query class to be absent from the context, so the model can predict the query only from what it stored in its weights. The two evaluations are the same sequence format as training; what differs is the distribution over classes and labels, and that distribution is what the paper varies.

## Formal statement

The findings are observations, each stated for the setup it was run in. A transformer trained on bursty data with a large number of rarely occurring classes learns in context, and both data properties are needed together:

![[A transformer trained on bursty data with rare classes learns in context]]

Under a uniform marginal over classes the two modes of learning trade off, and a skewed Zipfian marginal lets them co-exist:

![[In-context and in-weights learning trade off under uniform training but co-exist under skew]]

Making the meaning of an item dynamic biases the model towards in-context learning:

![[Dynamic meanings bias a transformer towards in-context learning]]

And the architecture matters: recurrent models matched to the transformer in depth, parameters and hidden size never learn in context on the 1600-class bursty data of Section 3.3:

![[Recurrent models do not learn in context on data that makes a transformer do so]]

## Evidence and limits

The evidence is [[chan2022data]], an empirical study on one data set and one model family. Its limits are the paper's own, and they bound every claim above:

- The experiments are on Omniglot image sequences with a small transformer (831,479 parameters at 12 layers) and integer labels; the paper does not test language models, and the link to in-context learning in language models is an interpretation it offers, not a result it shows.
- In-context learning is evaluated on previously seen labels (0 and 1) on novel image classes, not on novel labels; the paper notes that this makes the evaluation harder for the model, not easier (Appendix B).
- The Zipf-exponent sweet spot is regime-specific: the paper says the exponent at which both modes co-exist may differ in another training regime (Section 3.2).
- The trade-off is characterized as a "bias": because the labels are fixed across training, an in-context strategy and an in-weights strategy give the same answer on the training data, and the evaluation sequences are ambiguous by design (Section 4).
- The architecture comparison is one data set, one sequence format and one training budget; it does not say that recurrent models cannot in-context learn on other data.

The page [[In-context learning]] collects the phenomenon and the explanations of it that are stated for controlled settings; this page is about what decides, in a trained model, which of the two kinds of learning it does.

## Relation to other ideas

- [[In-context learning]] is the phenomenon one side of the contrast measures: the model learns a new task from examples in its input, with no weight updates.
- [[Emergent capabilities]] is the broader question of when an ability appears at all; [[chan2022data]] add a data-side answer — in-context learning emerges when the training distribution has the properties that promote it — beside the scale-side answers of [[wei2022emergent]] and the metric-side account of [[schaeffer2023emergent]].
- [[In-context learning as gradient descent]] and [[In-context learning as Bayesian inference]] are the two explanations of the mechanism of in-context learning; this page is about the training distribution that decides whether the ability emerges, not about the computation it runs once it has.
- [[Induction heads]] are the copying circuit whose formation coincides with a jump in in-context ability in language models; [[chan2022data]] do not study the circuit, but their burstiness result — repeated classes inside one context — raises in-context learning, and [[Induction heads]] reports that the heads that copy a repeated pattern form when in-context ability jumps; the connection between the two is not stated by either paper.
- [[Recurrent networks]] are the architecture the paper compares against the transformer: matched on depth, parameters and hidden size, they never learn in context on data that makes a transformer do so.
