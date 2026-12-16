---
type: result
summary: "Among degree-D polynomials normalized to have second moment one under the null, the normalized low-degree likelihood ratio maximizes the expected value under the planted distribution."
rigor: proved
kind: proposition
provenance: published
source: "[[kunisky2020notes]]"
locator: "Proposition 1.15"
assumes: []
uses: ["[[Low-degree likelihood ratio]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: []
quantity: []
models: []
architectures: []
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on $\mathbb{R}^N$ with $\mu$ absolutely continuous with respect to $\nu$, let $\Lambda^{\le D}$ be the [[Low-degree likelihood ratio|degree-$D$ low-degree likelihood ratio]] for a fixed degree $D$, and let $q$ be a polynomial of degree at most $D$ in the $N$ coordinates of the observation. Among all such $q$ with $\mathbb{E}_{Y\sim\nu}[q(Y)^2]=1$, the expected value $\mathbb{E}_{Y\sim\mu}[q(Y)]$ is largest at $q=\Lambda^{\le D}/\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}$, and the maximum value is $\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}$.

```quote
#### Proposition 1.15 .

The unique solution $f^{*}$ of the optimization problem

$$\begin{array}[]{ll}\text{maximize}&\displaystyle\mathop{\mathbb{E}}_{\bm{Y}\sim\mathbb{P}_{n}}[f(\bm{Y})]\\[10.0pt]
\text{subject to}&\displaystyle\mathop{\mathbb{E}}_{\bm{Y}\sim\mathbb{Q}_{n}}[f(\bm{Y})^{2}]=1,\\[10.0pt]
&f\in\mathcal{V}_{n}^{\leq D},\end{array}$$

(1)

is the (normalized) $D$-LDLR

$$f^{\star}=L^{\leq D}_{n}/\|L^{\leq D}_{n}\|,$$

and the value of the optimization problem is $\|L_{n}^{\leq D}\|$.
```

> [!notation]
> - $q$ — a polynomial of degree at most $D$ in the coordinates of the observation.
> - $Y$ — the observation vector.

## Proof

The objective is $\mathbb{E}_{\mu}[q]=\langle\Lambda,q\rangle_\nu$ and the constraint is $\lVert q\rVert_{L^2(\nu)}=1$. By the Cauchy–Schwarz inequality the objective is at most $\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}$, with equality at the normalized projection, as in the proof of Proposition 1.15 of [[kunisky2020notes]].

## Remarks

- The source writes the projection as `L_n^{\leq D}` and the norm as `\|L_n^{\leq D}\|`; this note writes $\Lambda^{\le D}$ and $\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}$.
- The statement is for every pair of distributions on $\mathbb{R}^N$ with a density, every finite $N$ and every degree $D$; it is a property of the low-degree likelihood ratio itself and not of any learning setup.
