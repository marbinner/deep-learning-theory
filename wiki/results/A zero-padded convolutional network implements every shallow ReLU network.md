---
type: result
summary: A zero-padded convolutional network of six channels and depth proportional to the number of shallow units implements every shallow ReLU network exactly, with a weight bound exponential in the depth of one unit.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2024rates]]"
locator: "Lemma 3"
assumes: ["[[The weights of a zero-padded convolutional network satisfy a product bound]]", "[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $2 \le s \le d$ be the filter size and $L_0 = \lceil (d-1)/(s-1) \rceil$ the depth one shallow unit needs. Every function of the shallow class with $N$ units and weight bound $M$ — a sum of $N$ rectified linear units of affine functions of the input, with the sum of the output coefficients times the sum of the directions and biases bounded by $M$ — is computed exactly by a convolutional network of filter size $s$, six channels and depth $N L_0$ with weight bound $3^{L_0+1} N M$:

$$f_{\boldsymbol{\theta}}({\boldsymbol{x}}) = f({\boldsymbol{x}}) \quad \text{for all } {\boldsymbol{x}} \in [0,1]^d,$$

where $f$ is the shallow network and $f_{\boldsymbol{\theta}}$ the convolutional network. The implementation is exact, not an approximation: the equality holds at every point of the cube. Here $\boldsymbol{x}$ is the input and $\boldsymbol{\theta}$ the weights of the convolutional network; the source writes both in bold.

```quote
Let $s\in[2:d]$ and $L_{0}=\lceil\frac{d-1}{s-1}\rceil$. Then, for any $f\in\mathcal{NN}(N,M)$, there exists $f_{\boldsymbol{\theta}}\in\mathcal{CNN}(s,6,NL_{0},3^{L_{0}+1}NM)$ such that $f_{\boldsymbol{\theta}}({\boldsymbol{x}})=f({\boldsymbol{x}})$ for all ${\boldsymbol{x}}\in[0,1]^{d}$.
```

> [!notation]
> - $N$ — the number of units of the shallow network.
> - $M$ — the weight bound of the shallow class: the sum over the units of the output coefficient times the sum of the directions and bias; and, in the statement, the bound of the convolutional class.
> - $L_0$ — the depth one shallow unit needs: $\lceil (d-1)/(s-1) \rceil$; the convolutional network of the lemma has depth $N L_0$, one block of $L_0$ layers per unit.
> - $s$ — the filter size of the convolutional layers, an integer with $2 \le s \le d$.
> - $\mathcal{NN}$ — the class of shallow networks: sums of rectified linear units of affine functions of the input, with the weight bound $M$ above; the source writes it with the script capital N and N.
> - $\mathcal{CNN}$ — the class of zero-padded convolutional networks of filter size $s$, $J$ channels and depth $L$ whose weights meet the product bound.
> - $\kappa(\theta)$ — the weight constraint of the source: the product over the layers of the layer norms, times the norm of the output weights.
> - $\boldsymbol{x}$ — the input, a vector in the cube $[0,1]^d$; the source writes it in bold.
> - $\boldsymbol{\theta}$ — the weights of the convolutional network; the source writes it in bold.
> - $\alpha$ — the smoothness index of the target class of the theorem that uses this lemma, written $\alpha = r + \beta$ with $r$ a non-negative integer and $0 < \beta \le 1$.
> - $r$ — the integer order of the differentiable derivatives of the target class, in the remark on the theorem that uses this lemma.
> - $\beta$ — the Hölder exponent of the derivatives of order $r$, in the remark on the theorem that uses this lemma.

## Proof

In the source, Lemma 3, with Lemma 2 below it. Lemma 2 implements one shallow unit by a convolutional network of depth $L_0$ and three channels with an explicit weight bound; Lemma 3 runs that construction over the $N$ units of the shallow network, giving a network of six channels and depth $N L_0$ — one block of $L_0$ layers per unit, as the source's proof of its Lemma 10 describes ("$NL_{0}$ convolutional layers") — with the weight bound $3^{L_0+1}NM$; the two lemmas are in the Supplementary Material.

## Remarks

- The lemma is a construction, not an approximation statement: the convolutional network computes the shallow network's function exactly at every input of the cube. The approximation rate of [[A convolutional network with one-side zero padding and a weight constraint approximates a Holder target at the rate of depth to the minus smoothness over the dimension]] follows by combining it with the shallow-network bound of the source's reference [37].
- The lemma's class has six channels and depth $N L_0$: the source's proof of its Lemma 10 builds "$NL_{0}$ convolutional layers" for the $N$ units and stores the intermediate values in the channels, so $NL_0$ is the depth and six the channel count. The theorem that uses the lemma, [[A convolutional network with one-side zero padding and a weight constraint approximates a Holder target at the rate of depth to the minus smoothness over the dimension]], states its bound for the class $\mathcal{CNN}(s,6,L,M)$ and says only that it "is a direct consequence of the approximation bound (5) and this lemma".
- The weight bound grows exponentially in the depth $L_0$ of one unit's implementation, $3^{L_0+1}$, and linearly in the number of units; the constraint $\kappa(\theta) \le M$ is what makes the covering-number estimate of the source's Theorem 7 sharp.
- The lemma says nothing about the weights being found by training: it says a setting of the weights computes the shallow function.