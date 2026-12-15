---
type: assumption
summary: "In a fully connected bias-free network with hyperbolic tangent activation, the output weights start at zero and the first coordinate of each hidden weight starts positive."
axis: [architecture, initialization]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

For $m\ge1$ and $d\ge2$ take a fully connected bias-free [[Two-layer network|two-layer network]] with scalar output

$$f_t(x)=\frac1m\sum_{j=1}^m a_j(t)\tanh(w_j(t)^\top x).$$

Train all $p=m(d+1)$ parameters. At the start $a_j(0)=0$ for all $j$. Write $u_j=w_j(0)$ and require only $u_j^{(1)}>0$ for the first coordinate. Thus the unknown tuple $U=(u_1,\ldots,u_m)$ ranges over an open set of dimension $D=md$. Repeated vectors are allowed.

> [!notation]
> - $a_j$, $u_j$, $U$, $D$ — output weight, initial hidden weight, tuple of initial hidden weights and number of free initial coordinates. A superscript in parentheses on a vector denotes an input coordinate.

## Remarks

The orientation convention selects one representative when the first coordinate is nonzero. Simultaneously reversing a hidden weight and its output weight preserves the function by oddness and acts by an orthogonal symmetry under gradient flow.
