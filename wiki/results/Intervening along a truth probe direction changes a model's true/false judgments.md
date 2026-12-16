---
type: result
summary: "In LLaMA-2 13B and 70B, shifting the group (b) hidden states along a linear truth probe's direction changes the model's TRUE/FALSE judgment, and mass-mean directions are more causally effective than logistic regression ones."
rigor: empirical
provenance: published
source: "[[marks2024geometry]]"
locator: "Section 6 and Table 2"
assumes: ["[[Simple factual true/false statements]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]", "[[Activation steering]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Linear probes]]"]
review: draft
---

On LLaMA-2 13B and 70B, take a [[Probing classifier|linear probe]] fitted on one of the paper's datasets (`cities`, `cities` with `neg_cities`, `larger_than`, `larger_than` with `smaller_than`, or the nonfactual `likely` dataset) and normalize its direction $u$ so that the probe assigns to the average false representation plus $u$ the probability it assigns to the average true representation. On held-out statements from `sp_en_trans`, presented as prompts ending “This statement is:”, adding $u$ to each group (b) hidden state, over the final token of the statement and end-of-sentence punctuation, or subtracting it, changes the model's probability difference between `TRUE` and `FALSE` in the direction of the intervention. The normalized indirect effect is positive across the probe types and training sets tested; mass-mean probe directions, the difference between the mean true and false representations, outperform logistic regression and contrast-consistent search directions in 7 of 8 experimental conditions, often substantially, despite similar classification accuracy on `sp_en_trans`.

```quote
In this section, we perform experiments which measure the extent to which these probes identify directions which are causally implicated in model outputs Finlayson et al. (2021); Geva et al. (2023); Geiger et al. (2021). To do this, we will intervene in our model’s computation by shifting the activations in group (b) (identified in §3) along the directions identified by our linear probes. Our goal is to cause LLMs to treat false statements appearing in context as true and vice versa. [...] Mass-mean probe directions are highly causal, with MM outperforming LR and CCS in 7/8 experimental conditions, often substantially. This is true despite LR, MM, and CCS probes all have very similar sp_en_trans classification accuracies.
```

## Method

The probes are fitted on one of `cities`, `cities` with `neg_cities`, `larger_than`, `larger_than` with `smaller_than`, or `likely`, using logistic regression, mass-mean probing or contrast-consistent search. The probes use the most downstream hidden state in group (b), which for LLaMA-2-13B is the layer 15 residual stream activation over the end-of-sentence punctuation token; the intervention adds or subtracts the normalized direction at each hidden state of group (b), that is, over the final token of the statement and end-of-sentence punctuation. Statements are presented in a few-shot prompt with examples labeled TRUE and FALSE and an unlabeled continuation “This statement is:”. The reported quantity is the normalized indirect effect computed from the average `TRUE` minus `FALSE` probability difference on true and false `sp_en_trans` statements (Sections 3 and 6.1).

## Remarks

The evaluation statements are from `sp_en_trans`, a curated template dataset of Spanish–English translation claims, and the intervention is applied to localized hidden states of simple statements; the paper does not test free-form natural text. The paper reports that probes trained on `likely`, which perform poorly on some truth datasets, still produced interventions that were sometimes effective, and that training on `larger_than` with `smaller_than` raised accuracy on `sp_en_trans` without helping the interventions as it did for `cities` (Section 6.2).
