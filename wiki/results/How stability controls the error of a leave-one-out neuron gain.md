---
type: result
rigor: proved
kind: theorem
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Real-valued labels]]", "[[Squared loss]]"]
independent-of: [architecture, initialization, algorithm, regime]
quantity: ["[[Leave-one-out gain of a selected neuron]]", "[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Leave-one-out gain of a selected neuron]]", "[[Change in population loss from a neuron at fixed weights]]"]
summary: The mean error is exactly a change of training size. A second deletion controls the extra variance from reusing the same examples for selection and scoring.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the [[Leave-one-out gain of a selected neuron|leave-one-out and training gains]] $Q,P$ on independent identically distributed examples, $n\ge3$. Fix the algorithm's randomness independently of the examples. Allow any measurable selection rule, with all displayed scores square integrable. Define $C_U(z)=F_U(z)-\mu_U$ and

$$D=\frac1n\sum_i\mu_{S_{-i}}-\mu_S,\qquad
V=\mathbb E[C_{S_{-1}}(z_1)^2],$$

$$J=\mathbb E\big[(C_{S_{-1}}(z_1)-C_{S_{-1,-2}}(z_1))^2\big].$$

Then the expected optimism of training gain and the error of leave-one-out satisfy

$$\mathbb E[P-\mu_S]=\mathbb E[P-Q]+\mathbb E D,\qquad
\mathbb E[Q-\mu_S]=\mathbb E D,$$

$$\sqrt{\mathbb E[(Q-\mu_S)^2]}
\le\sqrt{\frac Vn+\frac{n-1}{n}J}+\sqrt{\mathbb E[D^2]}.$$

Here the rule need not be symmetric in the order of its inputs. The definition of $J$ above uses the first remaining position for the extra deletion. For an order-dependent rule replace $J$ by the mean of the corresponding expectations over all ordered pairs of distinct indices.

> [!notation]
> - $C_U$, $D$ — centered pointwise gain and change in mean population gain upon deletion.
> - $V$, $J$ — mean conditional score variance and mean squared change in the centered score after another deletion.

## Proof

Write $S_{-i,-j}$ for the sample with both examples removed. Let $A_i=C_{S_{-i}}(z_i)$ and $A_{ij}=C_{S_{-i,-j}}(z_i)$ for $i\ne j$. Both have conditional mean zero given all examples except $i$. Since $Q-\mu_S=D+\sum_i A_i/n$, taking expectations proves the two identities.

**Why a second deletion appears.** The variable $A_{ji}$ does not involve example $i$. Thus $\mathbb E[A_i A_{ji}]=0$. Interchange indices for the other cross term. The twice-deleted product $\mathbb E[A_{ij} A_{ji}]$ also vanishes by conditional independence and centering given all other points. Consequently

$$\mathbb E[A_i A_j]=\mathbb E[(A_i-A_{ij})(A_j-A_{ji})].$$

Bound the product by half the sum of the two squares. In the second moment of $\sum_i A_i/n$, the $n$ diagonal terms give $V/n$. Each singly deleted list has the same distribution. Averaging the remaining terms gives an upper bound $(n-1)J/n$ by the ordered-pair definition. For a permutation-invariant rule any ordered pair gives the same expectation. The triangle inequality in mean square now gives the result. ∎

> [!notation]
> - $A_i$ — centered score on the indexed example, with a second index for another deletion.

## Remarks

The bound concerns the full selected function's population gain. Comparing a forecast to the neuron reached during training adds a separate error. An index change is a diagnostic for instability. It does not measure $J$, since different indices can produce similar functions and a fixed index can change direction.
