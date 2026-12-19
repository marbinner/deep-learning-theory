---
type: result
summary: "In LLaMA-2 13B and 70B, a truth probe trained on statements together with their negations reaches higher accuracy on true/false datasets it was not trained on than the same probe trained on the statements alone."
rigor: empirical
provenance: published
source: "[[marks2024geometry]]"
locator: "Section 5.3 and Figure 5(a)"
assumes: ["[[Simple factual true/false statements]]", "[[Causal language modeling on natural text]]", "[[Mass-mean probing]]"]
unreported: [initialization, target]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Concept activation vectors]]", "[[Probing]]"]
review: draft
---

On LLaMA-2 13B and 70B, take a [[Probing classifier|linear probe]] on the most downstream hidden state of group (b), the activations over the final token of the statement and the end-of-sentence punctuation that [[Activation patching (definition)|activation patching]] implicates in the model's TRUE/FALSE prediction. Trained on the `cities` dataset and tested on the datasets it was not trained on, it reaches a higher average accuracy than the same probe trained on `cities` together with `neg_cities`, its negations with the word "not" inserted; the effect is largely an improvement on `neg_sp_en_trans`, the negated version of another dataset, and it also appears when the training set gains the opposite template, `larger_than` with `smaller_than`, although those two datasets are structurally different from the rest of the paper's datasets. The paper's reading is that training on a statement and its opposite mitigates the effect of features whose correlation with truth has opposite sign in the two, such as "close association", so that the direction the probe finds is less tied to them.

```quote
Training on statements and their opposites improves generalization (Fig. 5(a)). When passing from cities to cities+neg_cities, this effect is largely explained by improved generalization on neg_sp_en_trans, i.e. using training data containing the word "not" improves generalization on other negated statements. On the other hand, passing from larger_than to larger_than+smaller_than also improves performance, despite both datasets being very structurally different from the rest of our datasets.
```

## Method

Probes are fitted on one of `cities`, `cities` with `neg_cities`, `larger_than`, `larger_than` with `smaller_than`, or `likely`, by logistic regression, mass-mean probing or contrast-consistent search, on a random 80% split of the training set and evaluated on all of the paper's true/false datasets, using the remaining 20% when the test set is the training set and the whole test set otherwise ([[marks2024geometry]], Section 5.2). Figure 5(a) reports the average accuracy over all datasets aside from those used for training, over the probe types and the model scales; the paper does not report the accuracy of a single probe type alone for this comparison.

## Remarks

The comparison is over the average of the test sets, and the paper reports that the improvement is concentrated on the negated statements; a probe trained on `cities` alone is not thereby shown to fail on other statements. Training on datasets and their opposites helps for `cities` but not for `larger_than`, which the paper reads as showing that there is more to be understood about how training on datasets and their opposites affects truth probes (Section 6.2). The result is on the LLaMA-2 family and on curated true/false statements of simple templates; the paper's limitation section says that it cannot disambiguate truth from related features such as being commonly believed or verifiable (Section 7.1).