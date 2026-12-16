---
type: result
summary: The PSI-epsilon, PSI-trace and PSI-expected flatness measures are functions of basis path values, which are invariant to positive rescaling, so all three measures are invariant.
rigor: proved
kind: theorem
provenance: published
source: "[[yi2019positively]]"
locator: "Theorem 4.1 and Definition 4.1"
assumes: ["[[Bias-free fully connected ReLU network]]"]
uses: ["[[Positively scale-invariant flatness]]"]
independent-of: [data, target, objective, initialization, algorithm, regime]
quantity: ["[[Positively scale-invariant flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

For a [[Bias-free fully connected ReLU network]], the basis path values are invariant to positive rescaling of hidden neurons and determine the network output. Any measure that is a function of these values is therefore invariant to positive rescaling. In particular, the three [[Positively scale-invariant flatness|PSI-flatness]] measures of Definition 4.1 are invariant to every positive rescaling of the network's hidden neurons.

```quote
#### Theorem 4.1

Given an ReLU NN model $f_{w}$ and a group of variables $g_{i}:\mathcal{W}\rightarrow\mathbb{R}$, $i=1,\cdots,z$ that are invariant to all the positively scaling transformations. If the measure $h$ is a function of these variables, i.e., $h(g_{1},\cdots,g_{z})$, then $h$ has positively scale-invariant property.
```

## Proof

The source observes that each PSI variable is unchanged by every positive scaling transformation, so any function of the PSI variables takes the same value on a parameter vector and on its rescaled version (Theorem 4.1). It then notes that the basis path values are PSI variables and that the three measures of Definition 4.1 are defined on them, which yields the invariance.

## Remarks

- The source calls the space of basis path values the PSI-space; the measures are the PSI-$\varepsilon$, PSI-trace and PSI-expected flatness of Definition 4.1.
- Invariance alone does not give a generalization bound; the source separately bounds the empirical PSI-$\varepsilon$ flatness in Theorem 5.1 under bounded layer-input norms and a Lipschitz loss.
