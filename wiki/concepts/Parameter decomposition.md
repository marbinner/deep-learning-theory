---
type: concept
summary: "Decomposing the weights rather than the activations into mechanisms that each explain part of the computation."
home: "[[Interpretability]]"
prerequisites: ["[[Circuits and mechanistic interpretability]]"]
frameworks: []
models: ["[[Toy model of superposition]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In three toy models with known ground-truth mechanisms, decomposing a trained network's weights into components that are faithful, minimal and simple recovers the mechanisms the network was built from — one component per feature even when the computations are shared or spread over layers.

**Parameter decomposition** is a family of methods that break a trained network's weights into a small set of parts, each of which is trained to explain one piece of the computation the network performs. Where [[Sparse autoencoders|sparse autoencoders]] and the dictionary-learning family decompose the *activations* of a network, parameter decomposition decomposes the *parameters*: the network's weights are written as a sum of [[Parameter component|parameter components]], optimized for three properties — faithfulness to the original weights, minimality of the number of components needed per input, and simplicity of each component. [[braun2025apd]] writes the components as full-rank vectors that span every layer; [[bushnaq2025spd]] writes each weight matrix as a sum of rank-one subcomponents localized in one layer and clusters the ones that co-activate. [[braun2025apd]] motivate this by the minimum description length principle, "which states that the shortest description of the data is the best one", and operationalise it as those three properties; the paper contrasts this parameters-first approach with the activations-first approach of sparse dictionary learning.

## Intuition

A network computes by moving its input through layers of weights. If the weights can be split into parts that each compute one interpretable function — one feature, one algorithm — and if only a few of those parts are active at a time, then the network's computation can be read off by looking at which parts are active. The two methods of this wiki implement this picture differently. Attribution-based Parameter Decomposition (APD) splits the whole parameter vector into full-rank components that span every layer, and scores each component's usefulness by gradient attributions: components with high attribution on a datapoint are summed into a sparse forward pass that is trained to reproduce the target model's output. Stochastic Parameter Decomposition (SPD) splits each weight matrix into rank-one subcomponents, each confined to one layer, and learns a causal importance function per subcomponent that predicts how ablatable it is on a datapoint, the subcomponents whose importance is low being ablated by a random amount; subcomponents that co-activate are then clustered into parameter components.

The methods are evaluated where the mechanisms are known: in toy models whose ground-truth mechanisms can be written down, so that a recovered component can be compared with the thing it is supposed to be. In the toy models of [[bushnaq2025spd]] the clusters of components are straightforward to identify because the ground truth is known; that paper says that in the general case, where the ground truth is unknown, an explicit clustering algorithm will be needed.

## The smallest model that shows it

The [[Toy model of superposition]] is the setting whose ground truth is easiest to state: its mechanisms are the $m_2$ rank-one matrices that carry one column of $W$ each, meant to carry the computation for one feature and used when that feature is active, up to interference terms from inactive features that the source expects to be small. Its input is a [[sparse one-hot feature inputs|sparse sum of one-hot features]] and it computes $\hat x = \varphi(W^\top W x + b)$ with $W \in \mathbb{R}^{m_1 \times m_2}$ and $m_1 < m_2$, so it must compress $m_2$ features through $m_1$ dimensions. APD finds components that match these matrices with a mean L2 ratio of $0.893$ and $0.935$ in the two settings (a shrinkage of $7$-$11\%$ in norm), and SPD finds them with both quantities between $0.99$ and $1.01$. The [[Toy model of compressed computation]] — a residual MLP with one width-$50$ layer computing $100$ piecewise-linear functions of its $100$ features — shows that one component per feature emerges even though the functions share neurons, and the [[Toy model of cross-layer distributed representations]] shows, in [[bushnaq2025spd]], that a component can span the layers when the neurons of one function are spread over several blocks; [[braun2025apd]]'s two-layer run of APD has more imperfections than its one-layer case, with more components representing two input feature computations rather than one.

## Formal statement

The three statements below are empirical observations on toy models with known ground-truth mechanisms; each is stated for the settings the sources ran, and none is a theorem about arbitrary networks.

![[Parameter decomposition recovers the ground-truth mechanisms of a toy model of superposition]]

![[APD learns a parameter component per feature in a toy model of compressed computation]]

![[SPD finds components that span layers in a toy model of cross-layer distributed representations]]

## Under which conditions

| Result | data | target | architecture | initialization | objective | algorithm | regime |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Parameter decomposition recovers the ground-truth mechanisms of a toy model of superposition | sparse one-hot feature inputs | input reconstruction target | toy model of superposition | not reported by the source | mechanistic description length objective | Attribution-based Parameter Decomposition | not reported by the source |
| APD learns a parameter component per feature in a toy model of compressed computation | sparse uniform feature inputs | not reported by the source | toy model of compressed computation | not reported by the source | mechanistic description length objective | Attribution-based Parameter Decomposition | not reported by the source |
| SPD finds components that span layers in a toy model of cross-layer distributed representations | sparse uniform feature inputs | not recorded | toy model of cross-layer distributed representations | not reported by the source | stochastic reconstruction objective | Stochastic Parameter Decomposition | not reported by the source |

## Evidence and limits

The evidence is empirical and comes from [[braun2025apd]] and [[bushnaq2025spd]], each on toy models whose ground-truth mechanisms are written down: [[braun2025apd]] uses the [[Toy model of superposition]] at two sizes, the [[Toy model of compressed computation]], and the two-layer [[Toy model of cross-layer distributed representations]]; [[bushnaq2025spd]] adds to these a variant of the toy model of superposition with an identity matrix inserted in the bottleneck and a three-block version of the cross-layer model. Three limits stand out.

- **Toy models only.** [[braun2025apd]] says challenges remain before APD can be applied to real-world models: computational efficiency, robustness to hyperparameters and more robust attribution methods, and says APD is currently only appropriate for studying toy models. [[bushnaq2025spd]] scales past APD's models but leaves a general clustering step and larger models to future work. Neither paper applies the method to a real network.
- **SPD reports a cleaner decomposition than APD.** APD's components are shrunk relative to the target weights (a mean L2 ratio of about $0.9$ in the toy model of superposition), which [[bushnaq2025spd]] say SPD avoids, and some of APD's components in the compressed-computation model partially represent secondary features. [[bushnaq2025spd]] report that APD's decomposition of the output matrix of the compressed-computation model into one component per feature was incorrect, and that APD fails on the toy model of superposition with an identity matrix $I\in\mathbb{R}^{m_1\times m_1}$ inserted in the bottleneck, at both sizes, while SPD finds the $m_2+m_1$ ground-truth subcomponents there.
- **Sensitivity to hyperparameters and seeds.** APD is sensitive to the top-$k$ of its sparse forward pass ([[bushnaq2025spd]]) and required extensive hyperparameter tuning ([[braun2025apd]]), and its components die during training, so the source trains $130$ components for $100$ features ($200$ in the two-layer model). SPD's two- and three-layer results are sensitive to random seeds, and its importance-loss coefficient has to be tuned: too small and one feature activates many subcomponents, too high and the causal importance values shrink below $1$.

[[bushnaq2025spd]] takes up [[braun2025apd]]'s claim that linear parameter decomposition does not suffer from [[Feature splitting and absorption|feature splitting]] — the faithfulness loss prevents adding components, since that would stop them summing to the original weights — and demonstrates it in the identity-matrix variant, where SPD finds the ground truth while APD fails to learn it. Neither paper decomposes the biases.

## Relation to other ideas

- **Sparse autoencoders and dictionary learning** decompose activations into features and are the main alternative. The [[Superposition]] setting is where the first of these toy models was first studied (Elhage et al., 2022); [[braun2025apd]] introduces the compressed-computation and cross-layer models, and [[bushnaq2025spd]] adds the identity-matrix variant and the three-block model. Parameter decomposition instead decomposes parameters, and its components can span layers and support computations in superposition.
- **Mechanistic interpretability** supplies the goal — mechanisms that explain behaviour — and the evaluation style: ablation of components and comparison with ground-truth circuits. [[Circuits and mechanistic interpretability|Circuits and mechanistic interpretability]] describes the project; this page describes one method family for reading mechanisms off the weights.
- **Superposition** is the phenomenon the toy model of superposition exhibits: features stored in fewer dimensions than there are features, with non-orthogonal directions. [[braun2025apd]] present its components as identifying minimal circuits in superposition directly, which they say has proven difficult for methods that build on sparse dictionary learning.
- **Low-rank structure** is bounded by the rank of the matrix: rank-based decompositions such as SVD or non-negative matrix factorisation can find at most $\operatorname{rank}(W)=\min(m_1,m_2)$ components ([[braun2025apd]]), while the ground-truth mechanisms of the superposition model number $m_2$. [[bushnaq2025spd]] read the output matrices of the compressed-computation models as a single full-rank component, where [[braun2025apd]] found one component per feature, which [[bushnaq2025spd]] report to be incorrect.