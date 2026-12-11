---
type: result
summary: With the attention pattern of every head frozen at the values it takes on one input, the logits are a linear function of the one-hot token vectors.
rigor: proved
kind: proposition
provenance: published
source: "[[elhage2021mathematical]]"
locator: "OV and QK Independence (The Freezing Attention Patterns Trick)"
assumes: ["[[Attention-only transformer]]"]
uses: ["[[Residual stream]]", "[[Output-value circuit]]", "[[Virtual attention head]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

Fix a token sequence and run the model once to record the attention pattern $P^h$ of every head. Replace every head's pattern by the recorded pattern and hold it fixed. Then the logits are a linear function of the one-hot token vectors: they are the direct path term $\mathcal{U}\mathcal{E}$ plus, for each head, the fixed pattern $P^h$ applied across positions to the output-value circuit $\mathcal{U}N^h\mathcal{E}$. Changing one token changes the logits only through the paths that start at that token.

```quote
The second time, you replace the attention patterns with the "frozen" attention patterns you collected the first time. This gives you a function where the logits are a linear function of the tokens! We find this a very powerful way to think about transformers.
```

## Proof

In the source, by the path expansion of the logits with the attention patterns treated as constants. Every term is then a tensor product in which the only dependence on the input is through the one-hot token vectors, and the sum of linear maps is linear. The attention pattern is the only nonlinearity in the path from a token to the logits; freezing it removes that nonlinearity.

## Remarks

- The statement is about the forward pass on one input, not about the function the model computes on all inputs: the recorded pattern is a function of the whole input, so the linear map depends on the input at which it was recorded.
- The source uses the freezing trick as a way to study the query-key and output-value circuits separately: the first pass depends on the query-key circuits alone, and with the patterns frozen the logits depend on the output-value circuits alone. It is the reason the two circuits can be analysed as independent objects.