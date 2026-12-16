---
type: result
summary: A transformer that can assign any binary labels to n distinct sequences whose tokens are all copies of one token needs at least square-root in n parameters.
rigor: proved
kind: theorem
provenance: published
source: "[[kajitsuka2025optimal]]"
locator: "Theorem 4.2"
about: ["[[Memorization capacity of transformers]]"]
assumes: ["[[Transformer with residual attention and feed-forward blocks (definition)]]", "[[Constant-token input sequences]]"]
independent-of: [target, regime, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Suppose a [[Transformer with residual attention and feed-forward blocks (definition)|transformer]] can shatter $n$ distinct [[Constant-token input sequences]]: for every assignment of binary labels to the $n$ sequences, there are parameters with which it outputs that label at the last position of every sequence. Then the transformer has at least $\Omega(\sqrt n)$ parameters.

```quote
Suppose a Transformer $\mathcal{N}:\mathbb{R}^{d\times n}\to\mathbb{R}^{n}$ defined by eq. 4 can shatter a set of $N$ distinct input sequences ${\bm{X}}^{(1)},\dots,{\bm{X}}^{(N)}\in\mathbb{R}^{d\times n}$ with $X^{(i)}_{:,k}=X^{(i)}_{:,1}$ for any $i\in[N]$ and $k\in[n]$, in the sense that for any label assignments $y^{(1)},\dots,y^{(N)}\in\{0,1\}$, there are parameters with which $\mathcal{N}({\bm{X}}^{(i)})_{n}=y^{(i)}$ holds for any $i\in[N]$.
Then, the Transformer $\mathcal{N}$ has at least $\Omega(\sqrt{N})$ parameters.
```

## Proof

The source proves the result in Appendix B.1.2. On constant-token sequences, permutation equivariance makes the tokens of each sequence equal at every block, so the softmax attention weights of every head are equal across positions and each self-attention layer acts on the sequence as a linear transformation of the token vector, independent of position. The whole transformer on these $n$ inputs can therefore be simulated by a feed-forward network with at most as many parameters, taking the first token of each sequence as input. The source invokes the bound that the VC dimension of a ReLU feed-forward network with $W$ parameters is at most $O(W^2)$; shattering $n$ sequences requires VC dimension at least $n$, hence $W=\Omega(\sqrt n)$.

## Remarks

- The source writes `N` for the number of sequences and `n` for their length; this wiki writes $n$ for the number of training examples and $T$ for the sequence length.
- Together with [[A transformer of width 14 memorizes next-token labels with square-root many parameters]], this shows that in the next-token setting the $\tilde O(\sqrt n)$ parameter count of the construction is optimal in its dependence on the number of examples up to logarithmic factors.
- The theorem is a lower bound on the parameter count of a transformer that shatters the sequences; it does not lower-bound the number of parameters of a transformer that merely fits one labelling, nor does it say anything about training.
