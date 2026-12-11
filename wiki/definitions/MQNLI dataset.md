---
type: definition
kind: object
axis: [data, target]
summary: A dataset of English natural language inference examples built from templates over quantifiers, negation and modifiers, labelled by a tree-structured natural logic.
source: "[[geiger2021causal]]"
locator: "Section 4, Multiply Quantified NLI Dataset"
review: draft
---

**MQNLI**, the Multiply Quantified Natural Language Inference dataset, is a dataset of English premise–hypothesis pairs whose labels are entailment, contradiction or neutral. The examples are generated from templates, and an empty token pads the sentences so that the premise and the hypothesis align token by token and every example aligns with every other; each pair of aligned subphrases then has a relation of its own. The label of an example is computed by an implementation of natural logic over the tree of those subphrases, so the definition fixes the data and the target together: the input is the pair of sentences and the target is the relation between them.

```quote
The Multiply Quantified NLI (MQNLI) dataset of Geiger et al. [2019] contains templatically generated English-language NLI examples that involve very complex interactions between quantifiers, negation, and modifiers. [...] The MQNLI examples are labeled using an algorithmic implementation of the natural logic of MacCartney and Manning [2009] over tree structures, and MQNLI has train/dev/test splits that vary in their difficulty.
```

## Remarks

- The source uses the hardest and fair split, in which the training set is the minimal set of examples that lets a symbolic model solve the dev and test sets, so that a model cannot succeed by memorising redundant training examples (Section 4).
- The dataset was introduced by Geiger et al. (2019), which the source cites; this note records the dataset as the source describes it.
- The empty-string token that pads every sentence to the same length is part of the dataset, not of the definition here.
