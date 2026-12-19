---
type: result
summary: "On a paren balance checker, the hypothesis that three heads compute the count and horizon tests recovers 93% of the loss, and the full hypothesis with all three claims recovers 72%."
rigor: empirical
provenance: published
source: "[[Chan et al. 2022]]"
locator: "Section 5.1 and the paren balance results post"
assumes: ["[[Parenthesis sequences of up to forty parentheses]]", "[[The paren balance checker is trained with binary cross-entropy loss]]"]
shows: []
quantity: ["[[Percentage of loss recovered]]"]
uses: ["[[Scrubbed expectation]]", "[[Resampling ablation]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [target, initialization, algorithm, regime]
about: "[[Causal scrubbing]]"
review: draft
---

A three-layer transformer with two attention heads and pre-layer norm, trained with binary cross-entropy loss on [[Parenthesis sequences of up to forty parentheses|parenthesis sequences]], classifies a sequence as balanced or unbalanced. The source tests three claims about how it does so. Claim 1 is that three heads pass important information to the output: heads 1.0 and 2.0 test the conjunction of the equal-count test and the start-open check, the count test, and head 2.1 checks that the nesting depth is never negative at any position, the horizon test. Claim 2 is that heads 1.0 and 2.0 depend only on their input at position 1, which depends on the output of head 0.0 at position 1, which computes the proportion of open parentheses, and on the embedding at position 1, which indicates whether the sequence starts with an open parenthesis. Claim 3 is that head 2.1 depends on the input at all positions where the nesting depth, read right to left, is negative. Testing the claims with [[Resampling ablation|scrubbing]] on 2000 scrubbed inputs sampled from 100,000 sequences, claim 1 recovers 93% of the [[Percentage of loss recovered|loss]] between the model's own loss and the randomized baseline, claims 1 and 2 together 88%, claims 1 and 3 together 84%, and all three together 72%. The performance recovered falls as the hypothesis becomes more specific, because a more specific hypothesis induces more activation replacements, often stacked several layers deep.

```quote
Testing these claims with causal scrubbing, we find that they are reasonably, but not completely, accurate:

| Claim(s) tested | Performance recovered |
| --- | --- |
| 1   | 93% |
| 1 + 2 | 88% |
| 1 + 3 | 84% |
| 1 + 2 + 3 | 72% |

As expected, performance drops as we are more specific about how exactly the high level features are computed. This is because as the hypotheses get more specific, they induce more activation replacements, often stacked several layers deep.
```

## Method

The source rewrites the model into a tree that computes the same function when given multiple copies of the input, assigns to every node a datum according to the hypothesis, and runs the treeified model on these inputs. The percentage of loss recovered is the scrubbed loss placed between the model's own loss and the loss of the randomized baseline, as defined in the [[Percentage of loss recovered]] note. The experiments are run on 2000 scrubbed inputs sampled from 100,000 sequences of parentheses.

## Remarks

- The result is what the source reports for this model on this dataset; it is not a statement about every paren balance checker or every dataset.
- The percentages are not fractions: the source notes that the percentage can exceed 100% or be negative, and is rather an arithmetic aid for comparing the magnitude of expected losses under various distributions.
- The source reports that the model is trained with binary cross-entropy loss, but does not report the initialization, the optimizer or the training algorithm, nor the regime; these are listed under `unreported`.
- The architecture is named under `architectures` because the source describes it as a three-layer transformer with two attention heads and pre-layer norm, but the source does not name a specific architecture page; the wiki's [[Transformers]] page covers attention-based sequence models.