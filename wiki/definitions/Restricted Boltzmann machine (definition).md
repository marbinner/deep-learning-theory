---
type: definition
kind: object
title: "Restricted Boltzmann machine (definition)"
summary: A probability model on binary visible and hidden units in which the only interactions are between a visible and a hidden unit, so that each layer is conditionally independent of the other given the first.
axis: [architecture]
source: "[[montufar2018restricted]]"
locator: "Section 3, Eq. (5)"
models: ["[[Restricted Boltzmann machine]]"]
review: draft
---

The **restricted Boltzmann machine** (RBM) with $d$ visible and $m$ hidden binary units is the family of distributions

$$q(x) = \frac{1}{Z(A,a,c)} \sum_{h \in \{0,1\}^m} \exp\bigl(h^\top A x + c^\top h + a^\top x\bigr), \qquad x \in \{0,1\}^d,$$

with interaction weights $A \in \mathbb{R}^{m \times d}$, biases $a \in \mathbb{R}^d$ of the visible units and $c \in \mathbb{R}^m$ of the hidden units, and partition function

$$Z(A,a,c) = \sum_{x \in \{0,1\}^d} \sum_{h \in \{0,1\}^m} \exp\bigl(h^\top A x + c^\top h + a^\top x\bigr).$$

Equivalently, the joint state $(x,h)$ of the two layers has energy

$$E(x,h) = -\,h^\top A x - c^\top h - a^\top x,$$

the joint distribution is $q(x,h) = \exp(-E(x,h))/Z(A,a,c)$, and $q(x)$ is its marginal over the hidden layer. The interactions form a bipartite graph between the $d$ visible and the $m$ hidden units, and no two units of one layer interact. Write $\mathcal{R}_{d,m}$ for the set of distributions that the model gives for some choice of $(A,a,c)$.

```quote
The restricted Boltzmann machine (RBM) is a special type of Boltzmann machine where the interactions are restricted to be between visible and hidden units, such that $I=\{\{i,j\}\colon i\in V,j\in H\}$. [...] Here $x$ is the state of the visible units, $y$ is the state of the hidden units, $Z$ is the partition function, and $\theta=(W,b,c)$ denotes the parameters, composed of the interaction weights $W=(w_{j,i})_{j\in H,i\in V}$, the biases of the visible units $b=(b_{i})_{i\in V}$, and the biases of the hidden units $c=(c_{j})_{j\in H}$. The RBM probability model with $n$ visible and $m$ hidden units is the set of probability distributions of the form (5), for all possible choices of $\theta$. We denote this set by $\operatorname{RBM}_{n,m}$.
```

> [!notation]
> - $h$ — the state of the hidden units of the RBM, a vector in $\{0,1\}^m$. The source writes `y`.
> - $A$ — the interaction weights of the RBM, in $\mathbb{R}^{m \times d}$; entry $A_{ji}$ weights hidden unit $j$ against visible unit $i$. The source writes `W`, which this wiki reserves for the weight matrix of a layer.
> - $a$ — the biases of the visible units, in $\mathbb{R}^d$. The source writes `b`, which this wiki reserves for the bias of a layer.
> - $c$ — the biases of the hidden units, in $\mathbb{R}^m$.
> - $E(x,h)$ — the energy of the joint state $(x,h)$ of the two layers.
> - $Z$ — the partition function of the RBM, which normalizes the joint distribution.
> - $q$ — a probability distribution on the visible states.
> - $\mathcal{R}_{d,m}$ — the set of distributions on $\{0,1\}^d$ that the RBM with $d$ visible and $m$ hidden units represents for some choice of its parameters. The source writes `RBM_{n,m}`.

## Remarks

- The source writes `n` for the number of visible units and `m` for the number of hidden units. This note writes $d$ visible and $m$ hidden, the wiki's input dimension and width.
- The model has $(d+1)(m+1)-1$ parameters: the $d m$ entries of $A$, the $d$ entries of $a$ and the $m$ entries of $c$.
- Given one layer, the units of the other are independent, with $\mathbb{P}(h_j = 1 \mid x) = 1/(1+\exp(-c_j - A_{j:} x))$ and $\mathbb{P}(x_i = 1 \mid h) = 1/(1+\exp(-a_i - A_{:i}^\top h))$. This is what makes Gibbs sampling alternate between the two layers, and it is why the model is called restricted: the interaction graph has no edges within a layer.
- The definition fixes only the architecture. A distribution in $\mathcal{R}_{d,m}$ is a probability model of the visible units, so results about the model say nothing about labels or about training.