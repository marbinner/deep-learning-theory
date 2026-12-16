---
type: result
summary: If a child feature fires only when a parent fires, the two cannot appear as distinct atoms in a locally optimal sparse dictionary unless their atoms align completely.
rigor: proved
kind: corollary
provenance: published
source: "[[dorrell2026optimality]]"
locator: "Section 4, Hierarchical Splitting & Absorption"
assumes: ["[[Nonnegative sparse dictionary learning with an L1 penalty]]", "[[A child feature never fires without its parent]]"]
uses: ["[[A locally optimal sparse dictionary satisfies a convex-hull condition on its features]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
review: draft
---

Under [[Nonnegative sparse dictionary learning with an L1 penalty|nonnegative L1-penalized dictionary learning]] with unit-norm atoms, suppose a child feature fires only when a parent feature fires, as in [[A child feature never fires without its parent]], and the child fires on some datapoints. Then, unless the atom for the parent and the atom for the child align completely and are identical, the pair cannot both appear as distinct atoms in a locally optimal dictionary: the convex-hull necessary condition fails because the distribution of the child feature while the parent is inactive is a single point where both features are inactive. The source interprets [[Feature splitting]] and [[Feature absorption]] as ways of constructing mutually exclusive categories that the dictionary can stabilize instead.

```quote
This ensures that, unless they align completely making them identical, no matter their cosine similarity, hierarchically related features are unstable and will not appear in optimal representations! Feature splitting stabilises hierarchically related features by constructing a feature for each lower-level feature.
```

## Proof

The source applies the necessary feature-feature condition of [[A locally optimal sparse dictionary satisfies a convex-hull condition on its features]] to a pair of hierarchically related features in its Section 4 ("Hierarchical Splitting & Absorption"). For the hierarchy, one of the convex hulls in that condition reduces to a single point where both features are inactive, so the condition can only be satisfied when the two atoms are identical.

## Remarks

The source uses the example of a lower-level feature "labrador" that activates only when the higher-level feature "dog" is active. It says feature splitting stabilizes the hierarchy by constructing a feature for each lower-level feature, making the learned features mutually exclusive, and that absorption can be seen as a similar route to stability. The condition is necessary for a local optimum under the objective; it is not a theorem about what a trained amortized encoder converges to.
