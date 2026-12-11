---
type: definition
kind: object
summary: A two-layer ReLU autoencoder trained to reconstruct sparse sums of one-hot features through a bottleneck of fewer dimensions than features.
axis: [data, architecture]
source: "[[braun2025apd]]"
locator: "Section 3.1"
review: draft
---

The **toy model of superposition** is a two-layer network trained to reconstruct its inputs. Its input $x \in \mathbb{R}^{m_2}$ is a [[sparse one-hot feature inputs|sparse sum of one-hot features]] on $[0,1]$; it computes

$$\hat x = \varphi(W^\top W x + b),$$

where $\varphi$ is the ReLU activation, applied entrywise, and $W \in \mathbb{R}^{m_1 \times m_2}$ is the single weight matrix of the model. The model has $m_1$ bottleneck dimensions and $m_2$ features, and typically $m_1 < m_2$, so it is forced to squeeze representations through an $m_1$-dimensional bottleneck.

```quote
Our first model is Elhage et al. (2022)'s toy model of superposition (TMS), which can be written as $\hat{x}=\text{ReLU}(W^{\top}Wx+b)$, with weight matrix $W\in\mathbb{R}^{m_{1}\times m_{2}}$. [...] Typically, $m_{1}<m_{2}$, so the model is forced to 'squeeze' representations through a $m_{1}$-dimensional bottleneck.
```

> [!notation]
> - $\hat x$ — the reconstruction the model produces.
> - $m_1$, $m_2$ — the dimensions of the bottleneck and of the input: the model has $m_1$ hidden units and $m_2$ input features.

## Remarks

- The source writes the weight matrix `W` for both layers, because the model ties them, the activation `\text{ReLU}`, and the dimensions `m_{1}` and `m_{2}` for the bottleneck and the input; here the activation is $\varphi$.
- The identity-matrix variant, $\hat x = \varphi(W^\top I W x + b)$ with $I$ the identity matrix of the bottleneck, is studied in [[bushnaq2025spd]] (Section 3.2), which says it was not previously studied. That paper also trains the model at two sizes: $5$ features in $2$ dimensions and $40$ features in $10$ dimensions.
- The model is a [[Linear autoencoder|linear autoencoder]] with a ReLU at the output, and it is the setting in which [[elhage2022superposition]] first exhibited superposition; the [[Superposition (definition)|definition of superposition]] is a property of its embedding matrix.