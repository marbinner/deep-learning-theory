---
type: definition
kind: quantity
summary: The learned equivariance of a feature map measures how much a transformation of the input is matched by a transformation of the features of a layer, as a correlation between feature maps of the transformed and of the original input.
source: "[[bruintjes2023affects]]"
locator: "Section 3, Equations (4) and (7)"
review: draft
---

Let $\Phi$ be the feature map of one layer of a neural network, the input $x$ mapping to it, let $T_g$ be the action of a transformation $g$ of a group $G$ on the inputs and on the feature maps, and let $\text{sim}$ be a similarity between two feature maps taking values in $[0,1]$; the source takes it to be the Pearson correlation, which does not depend on the magnitude of the activations. The **learned invariance** of feature $c$ of the layer with respect to $g$ is the similarity between feature $c$'s map on the transformed input and on the original one, and the **learned equivariance** of the feature is the maximum of that similarity over every feature of the layer, each feature compared with the transformed feature map of every feature:

$$\text{Invariance}(\Phi_c, g) = \text{sim}\bigl(\Phi(T_g(x))_{c},\, \Phi(x)_{c}\bigr), \qquad \text{Equivariance}(\Phi_c, g) = \max_{c' \in \mathcal{C}} \text{sim}\bigl(\Phi(T_g(x))_{c},\, T_g(\Phi(x))_{c'}\bigr),$$

where $c$ and $c'$ index the features of the layer, $\Phi_c$ is feature $c$ of the feature map, and $\mathcal{C}$ is the set of features. Averaging over the features gives the layer's score. Invariance is the special case in which a feature matches itself, so the equivariance score is at least the invariance score; the source refers to the two together as learned equivariance. A layer has learned equivariance to $G$ when its score is high for every $g$ in $G$. This is a measured property of a trained network, not the exact [[Equivariant network (definition)|equivariance]] of a function.

```quote
To measure the equivariance of a feature $c$ we find the maximum similarity between $f(T_{g}(x))_{c}$ and $T_{g}(f(x))_{c^{\prime}}$ over all features $c^{\prime}\in C$, for a given transformation $g$: [...] given a similarity function $S:\mathbb{R^{H\times W}}\times\mathbb{R^{H\times W}}\to[0,1]$. Given equivariance measures for each feature, we can average these measures for all features in a layer to compute a layer's equivariance. Note that if a feature is invariant w.r.t. $T_{g}$, we will measure an equivariance score that is at least as high as the invariance score. As invariance is a special case of equivariance, this behavior of our measure is intended.
```

> [!notation]
> - $\Phi$ — the feature map of one layer of the network, as a map from an input to its output features; $\Phi_c$ is feature $c$ of that map. The source writes it `f`; the wiki gives `f` to the function a whole model computes.
> - $\mathcal{C}$ — the set of features of a layer; the source writes it `C`.
> - $c$ — the index of a feature of a layer, as in the source; $c'$ the index of the feature a transformation is matched with.
> - $T_g$ — the action of the transformation $g$ on the inputs and on the feature maps, as in [[Equivariant network (definition)]].
> - $G$ — the group of transformations the score is measured for.
> - $g$ — an element of the group $G$.
> - $\text{sim}$ — the similarity between two feature maps, taking values in $[0,1]$; the source uses the Pearson correlation. The source writes it `S`; the wiki gives `S` to the training sample.

## Remarks

- The measure is of what a trained network does on a sample, not of the function class it was built from: an [[Equivariant network (definition)|equivariant network]] has the exact property by construction, and a network with no symmetry in its architecture can still score high here.
- The maximization over features is what separates equivariance from invariance: a group of features that each activate for one transformation of the group scores high on equivariance while no single feature is invariant. The source's Figure 7(b) shows this pattern in the early layers of the models it tests.
- The similarity is the Pearson correlation, chosen because cosine similarity tracks the magnitude of the activations (Section 3.3 of the source); the source verifies the measure on hand-crafted invariant and equivariant CNNs, where it measures what it should (Section 4.1).
- The transformation must map a discrete domain to itself, so the measure applies to affine transformations of a grid — integer shifts and multiples of 90 degrees — and not to continuous rotations or general scalings (the source's Limitations).
- A high score says the features transform together under `g`; it does not say that the prediction of the network is invariant or equivariant, which the source measures separately at the output.