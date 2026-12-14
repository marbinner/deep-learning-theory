---
type: result
kind: theorem
rigor: proved
provenance: published
summary: For every Mercer kernel and every sample size below the number of monomials of degree 2^(L-1), kernel regression on the hierarchical target has risk bounded below by a power of the last layer's coefficient.
source: "[[allen2020backward]]"
locator: "Theorem H.1"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Hierarchical target network]]", "[[Kernel regression with a fixed kernel]]", "[[Fewer samples than monomials of the target's degree]]"]
independent-of: []
about: ["[[Role of depth in feature learning]]", "[[Limitations of the kernel regime]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the inputs be [[isotropic Gaussian covariates|isotropic Gaussian]] in $\mathbb{R}^d$ and let the target be a [[hierarchical target network]] of depth $L \le (\log\log d)/100$ with $m_\ell = 1$, $\alpha_L < 0.1$, and the weight vectors $W^\star_{\ell,0}$ and $W^\star_{\ell,1}$ drawn independently and uniformly from the vectors with $2^{L-1}$ nonzero entries, each equal to $1/\sqrt{2^{L-1}}$, the other weight matrices being $1$. Then for every Mercer kernel $K$ and every sample size $n \le \frac{1}{1000}\binom{d}{2^{L-1}}$, for at least $99\%$ of the target functions drawn this way, every [[kernel regression with a fixed kernel|kernel regression]] $\mathfrak{K}$ has population risk

$$\mathbb{E}_{x \sim \mathcal{N}(0, I_d)}\bigl(G^\star(x) - \mathfrak{K}(x)\bigr)^2 = \Omega\bigl(\alpha_L^2 \log^{-2^{L+2}} d\bigr).$$

```quote
For every $d>1$, every $L\leq\frac{\log\log d}{100}$, every $\alpha_{L}<0.1$, every (Mercer) kernels $K:\mathbb{R}^{d\times d}\to\mathbb{R}$,
and $N\leq\frac{1}{1000}{d\choose 2^{L-1}}$,
for every $N$ i.i.d. samples $x^{(1)},\dots,x^{(N)}\sim\mathcal{N}(0,1)$,
the following holds for at least $99\%$ of the target functions $G^{\star}(x)$ in the aforementioned class (over the choice in $\mathcal{S}_{p}$).
For all kernel regression functions

$$\textstyle\mathfrak{K}(x)=\sum_{n\in[N]}K(x,x^{(n)})\cdot v_{n}$$

where weights $v_{i}\in\mathbb{R}$ can depend on $\alpha_{1},\cdots,\alpha_{L},x^{(1)},\dots,x^{(N)},K$ and the training labels $\{y^{(1)},\cdots,y^{(N)}\}$, it must suffer population risk

$$\operatornamewithlimits{\mathbb{E}}_{x\sim\mathcal{N}(0,\mathbf{I}_{d\times d})}\left(G^{\star}(x)-\mathfrak{K}(x)\right)^{2}=\Omega(\alpha_{L}^{2}\log^{-2^{L+2}}(d))\kern 5.0pt.$$
```

## Proof

In the source, Appendix H.1, Theorem H.1 and its sketch proof. The proof reduces the Gaussian input to its signs, writes the target as a polynomial of degree $2^{L-1}$ in those signs, and applies the lower bound of Allen-Zhu and Li (2019) for learning a sparse polynomial of that degree by a kernel method.

## Remarks

- The theorem is a lower bound for every Mercer kernel at once, and for any weights that may depend on the kernel, the samples and the labels; it therefore covers kernel ridge regression.
- The source also proves the same order of lower bound for linear regression over a fixed feature map (Theorem H.3) and for two-layer networks whose activation has degree at most $2^L$ on a width-one target (Theorem H.7).
- The bound is claimed for sample sizes up to $\frac{1}{1000}\binom{d}{2^{L-1}}$; the source proves nothing above it, and Remark H.2 says only that below this size no kernel method reaches an error of even $1/d^{0.01}$. The regime is therefore the range in which the lower bound is claimed, not a condition the theorem needs of its setting.
- The bound is stated for the hard instance in which every layer has width one. The source notes that its positive result learns this target in polynomial time (Section H.1), so the two bounds are for the same target class.
