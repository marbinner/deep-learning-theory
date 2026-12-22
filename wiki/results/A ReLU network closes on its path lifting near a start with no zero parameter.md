---
type: result
summary: "Near every parameter vector with no zero entry, the parameters of a ReLU network are a function of its path lifting and of the conservation laws, so that gradient flow closes on the path lifting for every loss."
rigor: proved
kind: corollary
provenance: published
source: "[[marcotte2026intrinsic]]"
locator: "Corollary 3.3; proof in Appendix F.3"
assumes: ["[[ReLU network with no zero parameter at initialization]]", "[[Smooth loss of the path lifting of a ReLU network near the start]]", "[[Gradient flow (definition)]]"]
uses: ["[[Intrinsic dynamic property]]"]
shows: ["[[Intrinsic dynamic property]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: [data, target, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Let $\psi$ be the *path lifting* of a ReLU network: a vector of products of weights, one for each path through the network, that determines the function which the network computes near a given parameter vector. For a two-layer network without biases it is the list of the matrices $v_j w_j^\top$, one for each hidden unit $j$ with input weights $w_j$ and output weights $v_j$. Then every $\theta_0$ with [[ReLU network with no zero parameter at initialization|no zero entry]] has a neighbourhood on which the parameter vector is a function of $\psi(\theta)$ and of the conservation laws of [[gradient flow (definition)|gradient flow]]. In particular $\theta_0$ has the [[intrinsic dynamic property]] with respect to $\psi$ on that neighbourhood: for every [[Smooth loss of the path lifting of a ReLU network near the start|smooth loss of the path lifting]], gradient flow closes on $\psi(\theta_t)$ until it leaves the neighbourhood.

This holds for multilayer perceptrons of any depth, and for networks with skip connections and with ReLU, linear and max-pooling units mixed.

```quote
For a general DAG ReLU network (resp. for an MLP with at least two neurons per layer), every element $\theta$ of the set $(\mathbb{R}\setminus\{0\})^{D}$ (resp. of the set $\Theta$ of Theorem 3.2) admits an open neighborhood $U$ in this set on which the intrinsic recoverability property (and thus the intrinsic dynamic property with respect to $\phi_{\mathtt{ReLU}}$) holds.
```

> [!notation]
> - $v_j$ — the output weights of hidden unit $j$ of a two-layer network.

## Proof

Appendix F.3 of the source. The conservation laws are the differences of squared norms of [[Balancedness and conservation laws]], one for each hidden unit. The path lifting and these laws together have a differential with no kernel, so that locally the parameters are a function of them.

## Remarks

- The state is not small. The path lifting has one entry for each path, in general more than the network has parameters. Its values lie on a set of smaller dimension: for two layers, the number of parameters less one for each hidden unit (Example 2.3 of the source). The result says that the rescaling symmetry can be divided out of training. It does not say that training is low-dimensional.
- It is local. Training leaves the neighbourhood when it drives a weight through zero, and the loss is another function of the path lifting once a hidden unit switches on or off for a training input.
- For a multilayer perceptron with at least two units in every layer, the input and the output layer included, the source allows one zero entry, and proves there that the known conservation laws are all there are (Corollary 3.4).
