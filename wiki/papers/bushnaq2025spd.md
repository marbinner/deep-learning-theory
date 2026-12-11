---
type: paper
title: "Stochastic Parameter Decomposition"
authors: [Lucius Bushnaq, Dan Braun, Lee Sharkey]
year: 2025
venue: arXiv preprint
arxiv: "2506.20790"
summary: Introduces Stochastic Parameter Decomposition (SPD), which decomposes each weight matrix into rank-one subcomponents with learned causal importance functions, and recovers ground-truth mechanisms in toy models with less tuning than APD.
review: draft
---

## What it shows

- Introduces Stochastic Parameter Decomposition (SPD) as a replacement for Attribution-based Parameter Decomposition (APD), which the paper says is impractical because of its computational cost and sensitivity to hyperparameters: SPD decomposes each weight matrix into a sum of rank-one subcomponents, each a column times a row vector confined to one layer, rather than full-rank components that span every layer, and clusters subcomponents that co-activate into parameter components.
- Keeps faithfulness (the subcomponents sum to the target weights) and minimality (as few subcomponents as possible are causally important for the output on a datapoint) of linear parameter decomposition and drops simplicity, since its subcomponents are already rank-one and localized; it optimizes faithfulness with the same mean-squared-error loss as APD.
- Defines causal importance formally as the extent to which a subcomponent can be ablated: a subcomponent is causally unimportant to the extent that it can be ablated by an arbitrary amount along a monotonic ablation curve without changing the model's output, and the loss makes the output of the masked model approximate the target's for the masks sampled from the curves.
- Learns each subcomponent's causal importance with a small MLP on its inner activation, trained through the reparametrization trick, and samples stochastic masks that ablate subcomponents; a penalty on the importance values keeps the functions from declaring everything important.
- Decomposes Elhage et al. (2022)'s toy model of superposition at two sizes and finds subcomponents that match the columns of the embedding matrix with the mean max cosine similarity and the mean L2 ratio both $\approx 1$, a closer match than APD, which showed shrinkage (mean L2 ratio about $0.9$).
- Adds identity matrices to the toy model and finds that SPD decomposes the embedding matrices into one subcomponent per input feature and each identity matrix into exactly as many subcomponents as it has rank, for a total with non-negligible norm equal to the number of features plus the rank of the identity; the paper says APD fails to learn ground truth mechanisms in this model, and demonstrates in it braun2025apd's claim that linear parameter decomposition does not suffer from feature splitting, because adding subcomponents cannot lower the losses further.
- Decomposes the toy model of compressed computation and finds one subcomponent per input feature in the MLP input matrix, matching the target model's neuron contributions closely, while the subcomponents of the MLP output matrix all co-activate as one full-rank component; the paper says APD's decomposition of the output matrix into one component per feature was incorrect, due to a poorly chosen top-$k$.
- Decomposes two-layer and three-layer residual MLPs of cross-layer distributed representations and finds one subcomponent per input feature that spans the layers, each computing one feature's function, and one output component spread over all the layers; the paper says APD struggled with more than two layers because of hyperparameter sensitivity.
- Reports sensitivity to random seeds in the two- and three-layer models, possibly due to unfavorable random initialization, and says the best causal importance functions for arbitrary models may need more expressivity than one function per subcomponent.

## Limits

The results are on toy models with known ground-truth mechanisms, and the paper says it decomposes models "slightly larger and more complex than was possible to decompose with APD" rather than real networks. The two- and three-layer cross-layer results are sensitive to random seeds. The importance loss coefficient has to be tuned: too small and one feature activates many subcomponents, too high and the causal importance values shrink below $1$. The causal importance functions in the paper take one scalar each, the subcomponent's own inner activation, which the paper says may not be expressive enough for arbitrary models. Biases are not decomposed.