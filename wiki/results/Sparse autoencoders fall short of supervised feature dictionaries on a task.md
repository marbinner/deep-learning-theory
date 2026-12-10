---
type: result
summary: On indirect object identification in GPT-2 small, sparse autoencoders find interpretable features but reconstruct the task's activations and control its attributes worse than supervised feature dictionaries.
rigor: empirical
provenance: published
source: "[[makelov2024principled]]"
locator: "Section 5.2"
assumes: ["[[Indirect object identification task]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Evaluating sparse autoencoders]]"]
review: draft
---

On the [[Indirect object identification task]] in GPT-2 small, sparse autoencoders trained on the task's prompts and sparse autoencoders trained on the model's pretraining distribution both find interpretable features for the task, but both fall short of supervised feature dictionaries built from the task's attributes. Task-specific autoencoders approximate the task's activations significantly worse than the supervised dictionaries, though not catastrophically, and full-distribution autoencoders fare notably worse than task-specific ones. Task-specific autoencoders can edit the position attribute, and to a small extent the indirect object attribute, but they require changing more features than the supervised dictionary.

```quote
We find that both types of SAEs find interpretable features for the task, but task-specific SAEs allow us to edit attributes by changing fewer features compared to full-distribution SAEs. However, both kinds of SAEs fall short of supervised dictionaries. [...] We find that the task-specific SAEs offer a significantly worse, but not catastrophically bad, approximation compared to the supervised feature dictionaries. Meanwhile, the full-distribution SAEs fare notably worse than the task SAEs. [...] We find that our SAEs can edit the Pos attribute and, to a small extent, the IO attribute, even though this requires changing more features compared to the supervised dictionaries.
```

## Method

The supervised dictionaries are built from the task's attributes: the indirect object, the subject and the position of the indirect object, with one feature per value of an attribute. The sparse autoencoders are trained on the activations at the locations of the indirect object identification circuit, which include attention-head outputs and queries, either on the task's prompts or on OpenWebText, with an $\ell_1$ penalty and the decoder directions constrained to unit norm. The task-specific autoencoders use a $16\times$ expansion factor, a dictionary size of 1024, a batch size of 1024, a learning rate of $0.001$ and 20,000 training examples. The evaluation compares the dictionaries on three axes: sufficiency and necessity of the reconstructions for the task, sparse controllability of an attribute by editing a small number of features, and interpretability of the features in terms of the attributes. The measure of control is the number of features changed and the weight of their contribution to the reconstruction; the measure of approximation is the logit difference after replacing activations by their reconstructions, normalized by the logit difference without intervention. The paper does not report the initialization of the autoencoders or the optimizer, and it says that the autoencoders were not tuned exhaustively.

## Remarks

The paper's abstract states the same shortfall: the autoencoders capture interpretable features for the task but are less successful than supervised features in controlling the model. The supervised dictionaries depend on a choice of attributes, which the paper says is a limitation, and the evidence is for one task and one language model, GPT-2 small. The paper also reports feature occlusion and feature over-splitting in the task-specific autoencoders; those are separate findings about what the autoencoders learn, not about the ranking of the dictionaries.
