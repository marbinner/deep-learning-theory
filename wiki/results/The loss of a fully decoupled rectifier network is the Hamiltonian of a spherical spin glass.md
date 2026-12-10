---
type: result
summary: Under independence, a redundant and uniform parameterization and a spherical constraint, the loss of a fully connected rectifier network is the Hamiltonian of a spherical spin glass of the order of its depth.
rigor: heuristic
provenance: published
source: "[[choromanska2015loss]]"
locator: "Section 3.4, with Section 10 for the constants"
assumes: ["[[Fully decoupled inputs across paths]]", "[[Reduction image with equally likely paths and uniform weights]]", "[[Spherical constraint on the weights]]", "[[Binary classification with two opposite labels]]"]
independent-of: [initialization, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Spin-glass models of loss landscapes]]"]
review: draft
---

Let the network be a fully connected feed-forward network with rectified linear units, one output and depth $D$, on a [[Binary classification with two opposite labels|binary classification task with two opposite labels]], with [[Fully decoupled inputs across paths|independent standard normal inputs attached to its paths]], replaced by a [[Reduction image with equally likely paths and uniform weights|reduction image whose paths are equally likely to be active and whose distinct weights are spread uniformly]], and with [[Spherical constraint on the weights|a spherical constraint on its weights]]. Write $s$ for the number of distinct weights of the image. Then the absolute loss and the hinge loss of the network, averaged over which paths are active, are both

$$\mathcal{L}_{\Lambda,D}(w)=\frac{1}{\Lambda^{(D-1)/2}}\sum_{i_1,\dots,i_D=1}^{\Lambda}J_{i_1\cdots i_D}\,w_{i_1}\cdots w_{i_D}$$

with $\Lambda=s$, that is the [[Spherical spin-glass Hamiltonian]] of order $D$ in $\Lambda$ spins, up to an additive constant, a multiplicative constant and a rescaling of the weights, none of which depends on the point at which the loss is evaluated. The order of the spin glass is the depth of the network, and its dimension is the number of distinct weights that the network keeps.

```quote
Given that one can show that after approximating $\mathbb{E}_{A}[Y]$ with $\hat{Y}$ both losses can be generalized to the following expression [...] and $\mathcal{C}_{1}$, $\mathcal{C}_{2}$ are some constants and weights $\tilde{w}$ are simply scaled weights $w$ satisfying $\frac{1}{\Lambda}\sum_{i=1}^{\Lambda}\tilde{w}_{i}^{2}=1$. [...] Note that after simplifying the notation by i) dropping the letter accents and simply denoting $\tilde{w}$ as $w$, ii) skipping constants $\mathcal{C}_{1}$ and $\mathcal{C}_{2}$ which do not matter when minimizing the loss function, and iii) substituting $q=\frac{1}{\Psi^{(H-1)/2H}}=\frac{1}{\Lambda^{(H-1)/2}}$, we obtain the Hamiltonian of the $H$-spin spherical spin-glass model of Equation 2 with spherical constraint captured in Equation 3.
```

## Derivation

In [[choromanska2015loss]]. The output of the network is written as a sum over the paths from the inputs to the output, each term a product of $D$ weights times the input attached to the path and an indicator of whether the path is active (Section 3.1). Averaging over the active paths replaces the indicator by its probability, and the independent inputs of the paths make the terms independent, so that the loss becomes a sum over ordered tuples of distinct weights of a Gaussian variable times the product of the weights. The constants of the two losses are collected into the additive term and the normalisation is chosen so that the sum has the form of the Hamiltonian (Section 3.4, and Section 10 for the two losses in full). The source says that it skips the technical details of the equivalence and defers them to its supplementary material.

## Remarks

- The source writes the depth `H` and the dimension `Λ`, and the input of a path `$X_{i,j}$`; this wiki writes $D$ for the depth and $\Lambda$ for the dimension of the Hamiltonian.
- The step from the network to the model is an approximation and not a proof about a network: the source replaces the network by a decoupled one, by a reduction image with few distinct weights and by a uniform image of that, and it states that no description of the optimization problem exists for a network with the dependencies of the real one (Section 3.3). The three assumptions are the content of the approximation.
- What the statement says is about the *form* of the loss, not about a trained network: it says that the loss, as a function of the weights, is a random homogeneous polynomial of degree $D$, and therefore that the counts and layers of the spherical spin glass apply to it.
- The order of the spin glass being the depth is the reason the model says anything about deep networks at all: the degree of the polynomial grows with the depth, and with it the energy of the threshold below which the critical points are ordered in layers.
