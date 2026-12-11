---
type: result
summary: "The universal neurons of GPT-2 fall into a few interpretable families: unigram, alphabet, previous-token, position, syntax and semantic neurons, with alphabet neurons for 18 of the 26 English letters."
rigor: empirical
provenance: published
source: "[[gurnee2024universal]]"
locator: "Section 4.3, Figures 1 and 4, and Figures 15 to 21"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Pretraining on OpenWebText and the Pile]]", "[[Independent random initializations]]"]
uses: ["[[Excess correlation]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [algorithm, regime]
about: ["[[Universality in interpretability]]"]
review: draft
---

The universal neurons of GPT-2, those whose [[excess correlation]] is above $0.5$, fall into a small number of families that the paper identifies by inspecting them and by testing them against algorithmically generated labels:

- **Unigram neurons**, the most common family, activate approximately if and only if the current token is a particular word or part of a word. They appear mostly in the first two layers and often come in near-duplicate copies that respond differently to capitalization and to the position of the fragment within the word.
- **Alphabet neurons**, a subclass of the unigram neurons, activate most strongly on a single letter and secondarily on tokens that begin with that letter. There are such neurons for 18 of the 26 English letters.
- **Previous-token neurons** activate as a function of the preceding token — for example when it contains a comma — and occur most often in layers 4 to 6.
- **Position neurons** activate as a function of the absolute position in the context, and are concentrated in layers 0 to 2.
- **Syntax neurons** activate selectively for basic linguistic features such as negation, plurals and verb forms, and are not concentrated in one part of the network.
- **Semantic neurons** activate for coherent topics, concepts or contexts, such as places in Canada, Japan or Latin America, or for a subdistribution of the training corpus.

```quote
Below, we qualitatively describe the most common families, and find our results replicate many findings previously documented in the literature. [...] A particularly fun subclass of unigram neurons are alphabet neurons (Figure 1), which activate most strongly on tokens corresponding to an individual letter, and secondarily on tokens which begin with the respective letter. For 18 of 26 English letters there exist alphabet neurons with $\varrho>0.5$ (Figure 17), with some letters also having several near duplicate neurons.
```

## Method

The models are five seeds each of GPT-2 small, GPT-2 medium and Pythia-160M, and the neurons studied are those whose excess correlation with the other four models is above $0.5$. After manually inspecting many of them, the authors built several hundred automated tests from labels computed from the vocabulary and from the NLP package spaCy — whether a token is all capitals, contains a digit, is a plural, has a given part of speech or dependency role, and so on — and for each label computed the reduction in variance when a neuron's activations over the 100-million-token corpus are conditioned on it. They then describe the most common families qualitatively.

## Remarks

- The families are a partial taxonomy: the paper says that many interpretable neurons are left undiscovered and uncategorized, especially the semantic ones, whose labels are hard to generate automatically ([[gurnee2024universal]], Section 4.3).
- The tests are correlational: a neuron that passes a label test activates on the same inputs as the label, which does not by itself show that the network uses the neuron for that feature. The paper turns to weights and interventions for the functional roles (Section 5).
- The finding is about which neurons are universal, not about how many features a model has: the universal neurons are a few percent of the neuron basis, and the paper says that individual neurons are often polysemantic.