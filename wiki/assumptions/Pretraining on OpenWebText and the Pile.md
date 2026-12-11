---
type: assumption
summary: "The GPT-2 models compared are trained on OpenWebText and Pythia-160M on the Pile."
axis: data
source: "[[gurnee2024universal]]"
locator: "Appendix A.3, Table 1"
review: draft
---

The data of the comparison are the pretraining corpora of the models: the GPT-2 small and GPT-2 medium replications are trained on OpenWebText, and Pythia-160M is trained on [[The Pile]]. The comparison itself is computed over a 100-million-token subset of the Pile test set, which is evaluation text.

```quote
dataset
OpenwebText
OpenwebText
Pile
[...]
Table 1: Hyperparameters of models
```

## Remarks

- The source names the corpora only in its Table 1, whose columns are GPT-2 small, GPT-2 medium and Pythia-160M: the two GPT-2 columns are trained on OpenwebText, and the Pythia column on the Pile. It does not describe either corpus.
- The condition covers both corpora because the finding that [[One to five percent of GPT-2 neurons are universal across random initializations]] states is one measurement over the three model families, while [[The universal neurons of GPT-2 fall into a few interpretable families]] is stated for the GPT-2 replications alone; the two corpora are the data of the two arms of the universality measurement, not two separate conditions.