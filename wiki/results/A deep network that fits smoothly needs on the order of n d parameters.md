---
type: result
summary: For a fully connected network of depth L, the parameter bound of the law of robustness reads as a Lipschitz constant of at least order the square root of n d over L p.
rigor: proved
kind: corollary
provenance: published
source: "[[bubeck2023universal]]"
locator: "Section 3, Eq. (3.1)"
assumes: ["[[Isoperimetric covariate distribution]]", "[[Labels in the interval from minus one to one]]", "[[Positive noise level]]", "[[Lipschitz parametrization by bounded parameters]]", "[[Training error below the noise level]]", "[[Dimension large compared with the Lipschitz bound]]", "[[One-Lipschitz activation]]", "[[Squared loss]]", "[[Inputs supported on a ball of radius r]]"]
independent-of: [initialization]
quantity: ["[[Lipschitz constant]]"]
about: ["[[Law of robustness]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Under the conditions of [[parameter lower bound for a smooth fit]] — inputs from a mixture of isoperimetric distributions, labels in $[-1,1]$, a positive noise level, a fit below the noise level, and a dimension large compared with the Lipschitz bound — and with the distribution of the inputs supported on a ball of radius $r$, let the model be a fully connected network with $L$ layers and $p$ parameters, whose activation is one-Lipschitz and whose parameters have magnitude at most $M$. Then, with probability at least $1-\delta$ over the sample, every such network that fits the sample below the noise level satisfies

$$\mathrm{Lip}(f) \ge \tilde\Omega\left(\sqrt{\frac{nd}{Lp}}\right),$$

where $\tilde\Omega$ hides logarithmic factors in the magnitude bound $M$, in the number of parameters $p$, in the radius $r$ of the inputs, in the number $Q$ of entries tied to one parameter, and in the failure probability $\delta$.

> [!notation]
> - $Q$ — the largest number of matrix entries or bias terms tied to a single parameter.

```quote
we require that the neurons are partitioned into layers $\mathcal{L}_{1},\dots,\mathcal{L}_{D}$, and that all connections are from $\mathcal{L}_{i}\to\mathcal{L}_{j}$ for some $i<j$. This includes the basic feed-forward case in which only connections $\mathcal{L}_{i}\to\mathcal{L}_{i+1}$ are used as well as more general skip connections. [...] Thus in this case the law of robustness (under the assumptions of Theorem 4) directly states that with high probability, any neural network in our class that fits the training data well below the noise level must also have:

$$\mathrm{Lip}(f)\geq\tilde{\Omega}\left(\sqrt{\frac{nd}{Dp}}\right)\,,$$
```

## Proof

In the source, Section 3. Its Lemma 3.1 bounds the Lipschitz constant of the parametrization of a multi-layer network by $J = r(MQp)^L$, so that the logarithm in the bound of [[parameter lower bound for a smooth fit]] contributes only a factor of order the depth and logarithms of the magnitude bound, the number of parameters, the radius and the number of tied entries. The statement above is that theorem applied to this class.

## Remarks

- The source writes the depth `D` and the bound on the parameters `W`; this note writes $L$ and $M$, the wiki's symbols for the depth and for the size of the parameters.
- The source states the bound for the broader class of networks whose neurons are partitioned into layers with every connection from an earlier layer to a later one, which includes fully connected networks, residual connections and convolutional architectures with shared weights. The statement above is the fully connected case; the bound is the same, and only the count of parameters tied together changes in the logarithm.
- The bound decreases with the depth, and the source notes that taken at face value it suggests distributing parameters towards depth rather than width, and that it can be sharpened to depend on the depth only through the product of the operator norms of the layers.
- The bound is a lower bound on the Lipschitz constant of any network that fits the sample, not a statement about the networks that training finds.
