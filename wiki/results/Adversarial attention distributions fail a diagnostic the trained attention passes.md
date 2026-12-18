---
type: result
summary: On four binary-classification tasks of jain2019attention, adversarial attention trained end-to-end diverges from the base model at unchanged F1, yet fails a diagnostic that the trained attention passes.
rigor: empirical
provenance: published
source: "[[wiegreffe2019attention]]"
locator: "Sections 3.2, 3.4 and 4"
assumes: ["[[English text classification corpora]]", "[[Supervised learning problem]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Attention map]]"]
unreported: [initialization, regime]
shows: ["[[Interpretability illusions]]"]
models: []
architectures: ["[[Recurrent networks]]"]
review: draft
---

On the four binary-classification tasks of the [[jain2019attention]] datasets that the paper's uniform-baseline test leaves — SST, IMDb and the MIMIC tasks Diabetes and Anemia, the two News datasets having been set aside — with the same single-layer BiLSTM and additive attention setup, [[wiegreffe2019attention]] find that attention's manipulability is real but overstated by the per-instance experiments. A model-consistent adversary — a full model trained with a loss trading the [[Total variation distance|total variation distance]] of its predictions against the [[Kullback-Leibler divergence|Kullback–Leibler divergence]] of its attention from the base model's — reaches instance-average divergences above 0.4 at F1 on par with the base model. But fed into the paper's diagnostic — an MLP trained on the frozen attention weights of the pretrained model to predict the label — the adversarial distributions are "usually completely incapable" of providing useful non-contextual guides, while the trained attention is not: the authors read this as evidence that the adversarial distributions "deprive the underlying model from some form of understanding it gained over the data". A separate uniform-weights model, with the LSTM's attention frozen to uniform over the hidden states, matches the attention model on three of the six tasks the paper first ran: on AG News and 20 Newsgroups the attention layer offers little or no improvement, so the paper concludes that these two datasets are not useful test cases for the debated question and sets them aside, keeping SST as borderline.

```quote
We offer these results as evidence that adversarial distributions, even those obtained consistently for a dataset, deprive the underlying model from some form of understanding it gained over the data, one that it was able to leverage by tuning the attention mechanism towards preferring ‘useful’ tokens.
```

## Method

The adversarial model is trained by stochastic gradient descent on a loss that sums, over the instances of a minibatch, the total variation distance between its prediction and the base model's minus a multiple of the Kullback–Leibler divergence between its attention distribution and the base model's; the multiplier trades prediction fidelity against attention divergence, and the paper reports the best F1 of models whose average attention divergence exceeds 0.4 (Table 4). The diagnostic trains an MLP on frozen attention weights and compares four guide settings: uniform weights, an MLP that learns its own attention weights, the base LSTM's attention weights, and attention weights from the consistently trained adversary (Table 3). The uniform guide setting weights the MLP's outputs equally across each instance, an unweighted baseline; the uniform-weights model of the baseline test is a separate model with the LSTM's attention frozen to uniform over the hidden states.

## Remarks

- The result is an observation over the datasets and the one LSTM setup tried; the paper leaves question answering, seq2seq models, other languages and human evaluation to future work (Sections 3.1, 6).
- The diagnostic MLP is a proxy: the paper calls its methods a "functionally-grounded evaluation ... without human evaluation" (Section 5), and the Anemia dataset is an outlier where the adversarial distributions do help the diagnostic, which the paper attributes to the dataset's skew towards positive examples that carry a handful of indicative tokens (Section 4).
- The paper's conclusion is definitional: whether attention is an explanation "depends on the definition of explainability one is looking for: plausible or faithful explanations (or both)" (Section 6). Under transparency or interpretability as the standard, the exclusivity requisite of [[jain2019attention]] is well-defined and its counterfactual framework has value; under plausible-rationale explainability it does not (Section 5).
- The uniform-weights result is a baseline argument, not a claim that attention is useless on these tasks; the paper does not test tasks where attention is necessary.