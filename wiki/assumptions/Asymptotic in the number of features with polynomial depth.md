---
type: assumption
summary: The number of features is large, the depth of the circuit the network emulates is at most a polynomial in it, and the sparsity is fixed; the interference is not given a value in the theorem that states the regime.
axis: regime
source: "[[hanni2024mathematical]]"
locator: "Theorem 8, with the asymptotic convention of Section 2"
review: draft
---

The number of features $N$ is large, the depth $D$ of the circuit that the network emulates is at most $O(N^c)$ for a constant $c$, and the sparsity $s$ is fixed as $N$ grows. The paper states its convention once, in the section on background and setup, and applies it to the $\tilde O$ and $\tilde\Omega$ statements throughout: "we assume that a large parameter $m$ is given and the `polylog(m)` scaling factors implicit in the $\tilde{O},\tilde{\Omega}$ asymptotics can be chosen in a suitable way to make the results hold", where `polylog(m)` stands for a power of the logarithm of $m$. The theorem that states this regime gives the interference $\varepsilon$ no value; in the ingredients that prove it, the output interference is what the error-correction analysis sets, $\tilde O(\sqrt{s^2/m})$ for one AND layer and $O(\log(m)\sqrt{s}/\sqrt{m})$ for the error-correction layer, so $\varepsilon$ is an output of the construction, not a quantity held fixed.

```quote
Let $\mathcal{C}:\{0,1\}^{m}\rightarrow\{0,1\}^{m}$ be a circuit of width $m$ and of depth $L=O(m^{c})$ polynomial in $m$. There exists a neural network of width $d=\tilde{O}(m^{\frac{2}{3}}s^{2})$ and with depth $2L$ such that ${\mathcal{M}_{w}}(\Phi\boldsymbol{b})$ $\varepsilon$-linearly $\mathcal{C}(\boldsymbol{b})$ for all but a negligible fraction of inputs $\boldsymbol{b}$ on which $\mathcal{C}$ is $s$-sparse.
```

> [!notation]
> - $N$ — the number of features, and the width of the circuit.
> - $D$ — the depth of the circuit that the network emulates.
> - $c$ — the exponent of the polynomial bound on the circuit's depth.
> - $\varepsilon$ — the interference of the read-off of the computed features.

The sparsity $s$ is the [[feature sparsity|sparsity]] of [[Feature sparsity]], held fixed as $N$ grows.

## Remarks

The source writes `m` for the number of features and the circuit's width, `L` for the circuit's depth and `d` for the width of the network; this page writes $N$, $D$ and $m$, as in [[A deep ReLU network emulates a sparse Boolean circuit with polynomial depth in superposition]]. The condition rules out circuits whose depth grows faster than any polynomial in the number of features, and finite-size statements: the theorem says what happens for a large $N$ with $s$ fixed, not at one finite $N$. The theorems that prove it also state a condition on the sparsity, $s = o(\sqrt{N})$ in this page's symbols, which [[A deep ReLU network emulates a sparse Boolean circuit with polynomial depth in superposition]] records in its Remarks.