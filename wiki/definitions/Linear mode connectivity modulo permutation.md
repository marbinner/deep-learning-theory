---
type: definition
kind: property
summary: Two networks are linearly mode connected modulo permutation when some permutation of the hidden units of one makes the loss barrier between it and the other zero.
source: "[[ainsworth2023git]]"
locator: "Conjecture 1 and Section 2"
uses: ["[[Loss barrier along a linear path]]", "[[Permutation symmetry of a neural network]]", "[[Linear mode connectivity (definition)]]"]
generalizes: ["[[Linear mode connectivity (definition)]]"]
review: draft
---

Two networks with parameters $\theta$ and $\theta'$ are **linearly mode connected modulo permutation** when there is a [[Permutation symmetry of a neural network|permutation symmetry]] $\varpi$ of their architecture such that the [[Loss barrier along a linear path|loss barrier]] between $\theta$ and $\varpi(\theta')$ is zero, or near zero:

$$\mathrm{Bar}\bigl(\theta, \varpi(\theta')\bigr) \approx 0 .$$

In words: after relabelling the hidden units of one network, the straight line between the two parameter vectors does not raise the loss above the interpolation of the endpoint losses. With $\varpi$ the identity this is [[Linear mode connectivity (definition)|linear mode connectivity]] of the two networks; the permutation adds the freedom to choose which unit of the second network corresponds to which unit of the first.

```quote
Most SGD solutions belong to a set whose elements can be permuted so that no barrier (as in Definition 2.2) exists on the linear interpolation between any two permuted elements. We refer to such solutions as being linearly mode connected (LMC) (Frankle et al.,, 2020), an extension of mode connectivity (Garipov et al.,, 2018; Draxler et al.,, 2018).
```

## Remarks

- The quoted passage states the conjecture that motivates the property, that most SGD solutions have it. The definition above is of the property itself, not of the conjecture: it says what it means for a pair of networks to have it, and the conjecture says how many SGD solutions do.
- The permutation is not unique. A network whose hidden units are all distinct has $m_1! \cdots m_{L-1}!$ permutations, and any of them that makes the barrier zero witnesses the property.
- The property is about the loss that the barrier is measured with. A pair can be linearly mode connected modulo permutation for the training loss and not for the test loss, or the other way round; a statement that uses the property names the loss.
- [[Permutation alignment of two networks]] is the procedure that searches for a permutation that makes the barrier small. The property is what the procedure tries to establish, and the conjecture says that a permutation making it hold exists for most SGD solutions.
