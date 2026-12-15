---
type: result
summary: The contextualized word representations of ELMo, BERT and GPT-2 are not isotropic in any non-input layer, the anisotropy is larger in higher layers, and in GPT-2's last layer two random words have almost perfect average cosine similarity.
rigor: empirical
provenance: published
source: "[[ethayarajh2019contextual]]"
locator: "Sections 1 and 4.1, Figure 1"
assumes: ["[[Next-token prediction on text]]"]
unreported: [data, architecture, initialization, objective, algorithm, regime]
shows: ["[[Anisotropy of embeddings]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Take the representations that [[BERT]]-base cased, [[GPT-2]] and ELMo (a two-layer biLSTM language model) give to words, in every layer of each model including its input layer, on the sentences of the SemEval semantic textual similarity tasks of 2012 to 2016, and sample word occurrences uniformly at random: the average cosine similarity between the representations of two randomly chosen words is not zero in almost every layer, so the representations are not uniformly distributed over directions but occupy a narrow cone. The anisotropy grows with depth: for GPT-2 the average cosine similarity of random words is about 0.6 in layers 2 to 8 and rises steeply from layer 8 to the last layer, where two random words have on average an almost perfect cosine similarity; the pattern holds for BERT and ELMo, with exceptions such as BERT's penultimate layer. The one exception among the models is ELMo's input layer, which produces static character-level embeddings without context.

```quote
In all layers of all three models, the contextualized word representations of all words are not isotropic: they are not uniformly distributed with respect to direction. Instead, they are anisotropic, occupying a narrow cone in the vector space. The anisotropy in GPT-2's last layer is so extreme that two random words will on average have almost perfect cosine similarity! [...] As seen in Figure 1, for GPT-2, the average cosine similarity between uniformly randomly words is roughly 0.6 in layers 2 through 8 but increases exponentially from layers 8 through 12.
```

## Method

The three models are the pretrained ones of an earlier version of the PyTorch-Transformers library, each pre-trained on its own language modelling task: ELMo with 2 hidden layers, BERT-base cased and GPT-2 with 12 each; each model's input layer counts as layer 0, the baseline against which the contextualization of the later layers is compared. The words analysed are those of the SemEval Semantic Textual Similarity datasets of 2012 to 2016 that appear in at least 5 unique contexts, and each layer's anisotropy is measured as the average cosine similarity between the representations of uniformly randomly sampled word occurrences, which is 0 for directionally uniform representations.

## Remarks

- The source reports the measure as a figure and as words: the average cosine similarity of random words is the "anisotropic baseline" of its Section 3.4.
- The finding is about the pretrained models as released, on one collection of English sentences; the paper does not train models and does not vary the objective, so what in training produces the anisotropy is not measured here. [[gao2019representation]] measures the same shape on models trained from scratch.
- The average cosine similarity of random words is the baseline the paper subtracts from its other measures (self-similarity, intra-sentence similarity, maximum explainable variance); on that adjusted scale, an anisotropic layer makes a word's representations look more context-specific than they are, which is why the paper reports its other findings on the adjusted measures.
- The source writes the baseline as a formula, `Baseline(f_ℓ)`; this note quotes no formula for it and names the quantity in words, so it declares no symbol for it.
- The paper attributes the finding's geometry to Mimno and Thompson (2017) and its reference point that a directionally uniform set has average cosine similarity 0 to Arora et al. (2017); neither paper has a note in this wiki, and no claim on this page rests on them.