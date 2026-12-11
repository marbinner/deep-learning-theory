---
type: result
summary: For a value inside the range of a uniform quantizer, rounding to the nearest level changes it by at most half the step between levels.
rigor: proved
kind: proposition
provenance: published
source: "[[nagel2021white]]"
locator: "Section 2.2"
assumes: ["[[Uniform affine quantization]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Quantization error]]"]
uses: ["[[Quantization error]]"]
review: draft
---

Let $r$ be a real value inside the range of a [[Uniform affine quantization|uniform quantizer]] with scale $s$, so that the smallest and largest representable values bracket $r$. Then the [[Quantization error|quantization error]] of $r$ satisfies

$$\lvert \Delta r \rvert \le \frac{s}{2}.$$

The bound is the error of rounding to the nearest level and nothing more: it does not bound the error of a value outside the range, which is clipped to an end of the range and can be changed by more than half a step.

```quote
If we want to reduce the clipping error we can expand the quantization range by increasing the scale factor. However, increasing the scale factor leads to increased rounding error as the rounding error lies in the range $\left[-\frac{1}{2}s,\frac{1}{2}s\right]$.
```

## Proof

The quantizer maps $r$ to the nearest of the levels $s(j - z)$ for integers $j$ between $0$ and $2^{\kappa}-1$, since $\lfloor r/s \rceil$ is the nearest integer to $r/s$ and the clamp does nothing inside the range. Two neighbouring levels are a distance $s$ apart, so the nearest one is at distance at most $s/2$. A value outside the range is mapped to an end of it, and if it is further than $s/2$ from that end the bound fails; the source states the bound for the rounding error and treats the error of a clipped value separately. The source asserts the bound in passing and gives no proof of it; the argument above is the wiki's.

## Remarks

- The source states the bound in the course of defining the scheme and choosing its range: a larger scale reduces the clipping error and raises the rounding error, and the choice of the range trades the two. This note bounds the rounding error alone.
- For a tensor whose entries are all inside the range, the squared error of the entries is at most $s^2/4$, and the mean squared error is at most that. The bound is on each entry and says nothing about how the errors of many entries combine in the output of a network, which is the subject of the empirical results on this page.
- The bound holds whatever the data, the target, the objective, the algorithm and the sizes are, because it is a property of the quantizer alone.
