---
type: paper
title: "A Theoretical View on Sparsely Activated Networks"
authors: [Cenk Baykal, Nishanth Dikkala, Rina Panigrahy, Cyrus Rashtchian, Xin Wang]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2208.04461"
summary: "Introduces the data-dependent sparse model and proves that LSH-routed sparse networks approximate Lipschitz functions on a low-dimensional subspace, while a dense model of random bottom layer needs exponentially larger width."
review: draft
---

## What it shows

- The data-dependent sparse model $\mathsf{DSM}(d,s,n_{\mathrm{final}})$: a network whose final layer is masked by an $s$-sparse, input-dependent indicator, $g(x) = (A \circ \mathsf{mask}(x))\, v(x)$, where $v$ is the representation up to the final layer; the paper simulates interpolation, $k$-nearest-neighbour regression, Top-$K$ routing, Switch Transformers, Scaling Transformers and the LSH model inside it (Sections 2.1 and 3).
- Theorem 4.1: for any $L$-Lipschitz target on $[-1,1]^d$ and inputs uniform on a $k$-dimensional subspace, an LSH-based learner reaches $\varepsilon$-uniform error with $O(kL\sqrt{d}^k \log(L\sqrt{d}/\varepsilon)/\varepsilon^k)$ samples and a hash table of size $O(L\sqrt{d}^k/\varepsilon^k)$, with forward-pass time $O(dk \log(L\sqrt{d}/\varepsilon))$ — the table size is exponential in $k$ but not in $d$ (Section 4, Theorem 4.1).
- Theorem 4.3: a dense model of width $n_{\mathrm{final}}$ with a random bottom layer needs $n_{\mathrm{final}} = \Omega((\sqrt{d}L)^k/(C\varepsilon)^k)$ width, and $\Omega(k(\sqrt{d}L)^k \log(2\sqrt{d}L/C\varepsilon)/(C\varepsilon)^k)$ samples, to learn the same class — so the inference time of the dense model is exponential in $1/\varepsilon$ against the sparse model's $O(dk \log(1/\varepsilon))$ (Section 4, Theorem 4.3 and Eq. (1)).
- The theorems state that the size and sample complexity match between the sparse and the dense model, and the difference is in the per-input computation: the sparse model is exponentially more efficient for inference (Section 4, closing paragraph).
- Experiments: on random Lipschitz targets, DSM and LSH models reach smaller mean squared error than dense models at the same number of activated units, and a random-hash sparse model underperforms the dense one — data-dependent sparsity is what helps (Section 5.2); on CIFAR-10 a CNN with a sparse penultimate layer matches or beats the dense CNN at the same number of activated units (Tables 4 and 6, Section 5.2).

## Limits

- The lower bound of Theorem 4.3 is for a dense model with a random bottom layer, not for every dense network (Section 4).
- The theory covers one sparse layer; composing DSM functions covers multiple sparse layers but the theorems are proved for a single one (Section 2.1).
- The experiments are small: two-layer networks, synthetic Lipschitz targets and CIFAR-10; the paper itself lists larger tasks as future work (Section 5.3).
- The approximation results are worst-case over the class of $L$-Lipschitz functions on the support; they say nothing about targets outside that class or off the support.

> [!notation]
> - $\mathsf{DSM}$ — the data-dependent sparse model of the source: a two-layer network whose final layer is masked by an input-dependent, sparse indicator.
> - $\mathsf{mask}$ — the input-dependent, $s$-sparse indicator that masks the final layer of the data-dependent sparse model.
> - $v$ — the feature map of the data-dependent sparse model, the source's `\phi`.
> - $A$ — the readout matrix of the data-dependent sparse model, applied after the mask.
> - $g$ — the function the data-dependent sparse model computes: the readout after the sparse input-dependent mask.
> - $s$ — the sparsity of the mask: the number of entries it keeps nonzero for one input.
> - $n_{\mathrm{final}}$ — the width of the dense model's final layer: the count the source writes as `t`, which this wiki renames because $t$ is training time.
> - $C$ — the constant of the lower bound of Theorem 4.3: positive and independent of $d$, $k$, $L$ and $\varepsilon$.
> - $\varepsilon$ — the target uniform error of the approximation, as the source's `\epsilon`.