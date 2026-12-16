---
type: result
summary: With the width much larger than the number of gating combinations, a globally gated deep linear network of depth L with squared loss fits any generic sample of at most d binom(M+L-2, L-1) examples exactly, and not more.
rigor: heuristic
provenance: published
source: "[[li2022globally]]"
locator: "Section 2, Memory Capacity"
assumes: ["[[Gated deep linear network (definition)]]", "[[Width much larger than the number of gating combinations]]", "[[Squared loss]]", "[[Random or generic training examples]]"]
independent-of: ["initialization", "algorithm"]
shows: []
quantity: ["[[Memory capacity of a network]]"]
uses: ["[[Memory capacity of a network]]"]
models: ["[[Gated deep linear network]]"]
architectures: []
review: draft
---

Consider a [[Gated deep linear network (definition)|gated deep linear network]] of depth $L$, with $L-1$ hidden layers, input dimension $d$, hidden width $m$ and $M$ gating units, under the [[Width much larger than the number of gating combinations|width condition]] $m \gg M^{L-1}$, and train it with the [[Squared loss|squared loss]]. Its output is linear in the effective inputs

$$x^{\mathrm{eff}}_{k_1,\dots,k_{L-1},j}(x) = g_{k_1}(x) g_{k_2}(x) \cdots g_{k_{L-1}}(x)\, x_j, \qquad k_1,\dots,k_{L-1} \in \{1,\dots,M\}, \quad j=1,\dots,d.$$

Because the gates are shared across layers, these effective inputs span

$$d \binom{M+L-2}{L-1}$$

independent dimensions, the number of combinations of $L-1$ gates selected from $M$ with repetition. The width condition lets the effective weights take any values in this space, so fitting the sample is linear regression on the effective inputs, and the [[Memory capacity of a network|memory capacity]] is the largest sample size with zero training error:

$$n \le d \binom{M+L-2}{L-1}.$$

For a sample of more [[Random or generic training examples|random or generic input-output examples]] no choice of parameters achieves zero training error; the capacity is independent of the learning algorithm.

```quote
To calculate the capacity of GGDLNs, note that the input-output relation
given by Eq.1 can be alternatively
expressed as $f({\bf x})=\sum_{m_{1},\cdots,m_{L},j}W_{m_{1},\cdots,m_{L},j}^{{\rm eff}}x_{m_{1},\cdots,m_{L},j}^{{\rm eff}}$,
which is a linear combination of the effective input $x_{m_{1},\cdots,m_{L},j}^{{\rm eff}}=g_{m_{1}}({\bf x})g_{m_{2}}({\bf x})\cdots g_{m_{L}}({\bf x})x_{j}$
($m_{l}=1,\cdots,M$;$j=1,\cdots,N_{0}$), with some effective weights
${\bf W}^{{\rm eff}}$ which is a complicated function of ${\bf a}$
and ${\bf W}$. Here $m_{l}$ is the index of the gatings in the $l$-th
layer. As the gating units are shared across layers, the effective
input ${\bf x}^{{\rm eff}}$ has $N_{0}\binom{M+L-1}{L}$ independent
dimensions. This combinatorial term represents the number of possible combinations of L gatings selected from M total number of gatings. Assuming $N\gg M^{L}$ such that the effective weight $W_{m_{1},\cdots,m_{L},j}^{{\rm eff}}$
can take any desired value in the $N_{0}M^{L}$ dimensional whole space, the problem of finding ${\bf W}^{{\rm eff}}$ with zero
training error is equivalent to a linear regression problem with input
${\bf x}^{{\rm eff}}$ and the target outputs. Therefore, the capacity
is equivalent to the number of independent input dimensions, given
by $P\leq N_{0}\binom{M+L-1}{L}$.
```

> [!notation]
> - $M$ — the number of gating units of the network.

## Derivation

The source counts effective input dimensions (Section 2, Memory Capacity): expanding Eq. (1) writes the network output as a linear combination of products of gates and input coordinates, with as many factors as the source has hidden layers. The number of distinct unordered combinations of that many gates chosen from $M$ is the binomial coefficient in the statement once translated to wiki depth, and each multiplies one of the $d$ input coordinates. The assumption that the width is much larger than the number of gate combinations lets the effective weights realize any vector in this space, so zero training error is possible exactly when the number of examples is at most the number of independent effective inputs. The source verifies this threshold numerically in Figure 1(b), where the training error becomes nonzero above the capacity.

## Remarks

- The source counts hidden layers with its `L`; in the wiki's depth $L$ the network has $L-1$ hidden layers, so the source's binomial coefficient becomes $\binom{M+L-2}{L-1}$.
- The source writes the result as `P <= N_0 binom(M+L-1, L)` and no more; it is a counting argument rather than a theorem with a stated proof, so it is recorded as heuristic.
- The statement assumes random or generic input-output examples, so the targets are generic as part of that condition; for at most the capacity the effective weights can realize the targets, while beyond that number the training error of generic examples becomes nonzero.
