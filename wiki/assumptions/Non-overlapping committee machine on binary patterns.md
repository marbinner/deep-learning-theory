---
type: assumption
summary: "The training set is P binary unbiased random patterns and the task is to store them: a committee machine whose K hidden units each read a disjoint block of N/K input coordinates, with the output the sign of the sum of the hidden votes."
axis: target
source: "[[monasson1996learning]]"
locator: "Section II"
review: draft
---

The task is the storage problem of a committee machine of a tree-like kind. The training set is a macroscopic number $P = \alpha N$ of binary unbiased random patterns: each input coordinate takes the value $\pm 1$ with equal probability, independently of the others, and the outputs to be learned are drawn from the binary unbiased distribution (and can be set to $+1$ without loss of generality) — there is no teacher network that generates the labels. The network is a [[Committee machine (definition)|committee machine]] whose $K$ hidden units are non-overlapping perceptrons: hidden unit $\ell$ reads only its own block of $N/K$ input coordinates, and the output is the sign of the sum of the $K$ hidden votes. The goal is to find weight vectors that classify every stored pattern with the correct output, i.e. to find a non-empty volume of consistent weights.

> [!notation]
> - $N$ — the number of input coordinates; each hidden unit reads a block of $N/K$ of them.
> - $P$ — the number of stored training patterns.
> - $\alpha$ — the load: the patterns per input coordinate, $P = \alpha N$.

```quote
We consider tree-like commitee machines composed of $K$ non-overlapping perceptrons with real-valued weights $J_{\ell i}$ and connected to $K$ sets of independent inputs $\xi_{\ell i}$ ($\ell=1,...,K$, $i=1,...,N/K$). Committee machines are characterized by an output $\sigma$ which is a binary function $f(\{\tau_{\ell}\})=\hbox{sign}(\sum_{\ell}\tau_{\ell})$ of the cells $\tau_{\ell}=\hbox{sign}(\sum_{i}J_{\ell i}\xi_{\ell i})$ in the hidden layer. [...] Given a macroscopic set of $P=\alpha N$ binary unbiased patterns patterns (the training set), the learning problem consists in finding a suitable set of internal representations ${\cal T}=\{\tau_{\ell}^{\mu}\}$ with a corresponding non zero volume
```

## Remarks

- The condition names the target and the architecture of the storage problem: the patterns are random and unbiased, not the labels of a teacher network, and each hidden unit reads its own block of the input. The inputs are the patterns themselves, so there is no separate data assumption; the Gaussian measure of the source's replica calculation is an internal device of the calculation, not a distribution of the inputs.
- The capacity is defined by the vanishing of the Gardner volume of consistent weights, equivalently of the entropies of the internal representations: the largest load at which the volume stays non-zero.
- The source also treats generalization, where a teacher network generates a learnable rule and a student of the same architecture infers it (Section VI), but the capacity result above is stated for the storage problem alone.
- This is the architecture variant called the tree-like committee machine; the fully connected variant, where every hidden unit reads the whole input, is the one [[aubin2019committee]] study, under [[Teacher committee machine on Gaussian inputs]].