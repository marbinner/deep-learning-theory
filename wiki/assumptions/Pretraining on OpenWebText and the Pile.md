---
type: assumption
summary: "The GPT-2 models compared are trained on OpenWebText and Pythia-160M on the Pile."
axis: data
source: "[[gurnee2024universal]]"
locator: "Appendix A.2; Appendix A.3, Table 1"
review: draft
---

The data of the comparison are the pretraining corpora of the models: the GPT-2 small and GPT-2 medium replications are trained on [[OpenWebText]], and Pythia-160M is trained on the Pile. The comparison itself is computed over a 100-million-token subset of the Pile test set, tokenized to a context length of 512 tokens.

```quote
We compute our correlations over a 100 million token subset of the Pile test set (Gao et al.,, 2020), tokenized to a context length of 512 tokens.
[...]
dataset
OpenwebText
OpenwebText
Pile
[...]
Table 1: Hyperparameters of models
```

## Remarks

- The source names which corpus each model is trained on only in its Table 1, whose columns are GPT-2 small, GPT-2 medium and Pythia-160M: the two GPT-2 columns are trained on OpenwebText, and the Pythia column on the Pile. The Pile test set is also named as the data over which the correlations are computed in Section 4.1 and Appendix A.2, and the Pile as the source of the subdistribution label in Section 4.3. It does not describe either corpus.
- The condition covers both corpora because the finding that [[One to five percent of GPT-2 neurons are universal across random initializations]] and [[The universal neurons of GPT-2 fall into a few interpretable families]] state is one measurement over the three model families; the two corpora are the data of the two arms of that measurement, not two separate conditions.