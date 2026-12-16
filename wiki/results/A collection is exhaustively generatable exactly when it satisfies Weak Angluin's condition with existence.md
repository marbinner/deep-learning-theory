---
type: result
summary: "A countable language collection admits exhaustive generation in the limit if and only if it satisfies Weak Angluin's Condition with Existence."
rigor: proved
kind: theorem
provenance: published
source: "[[charikar2024exploring]]"
locator: "Theorem 4"
assumes: ["[[Language generation in the limit (definition)]]"]
uses: ["[[Exhaustive language generation (definition)]]", "[[Weak Angluin's condition with existence (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

A countable language collection $\mathcal{C}$ can be [[Exhaustive language generation (definition)|exhaustively generated]] in the limit if and only if it satisfies [[Weak Angluin's condition with existence (definition)|Weak Angluin's Condition with Existence]].

```quote
A countable language collection $\mathcal{C}$ can be exhaustively generated if and only if it satisfies Weak Angluin’s Condition with Existence.
```

## Remarks

The characterisation is established by Proposition 6.1 (necessity) and Proposition 6.2 (sufficiency) of the source. The sufficiency algorithm needs an oracle that tells, for any pair of indices $i,j$, whether $L_i\setminus L_j$ is finite. With the standard membership-query oracle, a strengthening called Weak Angluin's Condition with Enumeration, which requires the finite witness sets to be computably enumerable, suffices (Proposition 6.3).

The condition is weaker than identifiability and stricter than being an arbitrary countable collection: there are collections that are exhaustively generatable but not identifiable in the limit (Example 9 of the source), and collections that can be exhaustively generated but not generated with breadth (Claim 5.2 of the source).
