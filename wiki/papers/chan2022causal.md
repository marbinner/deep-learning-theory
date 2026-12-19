---
type: paper
title: "Causal Scrubbing, a Method for Rigorously Testing Interpretability Hypotheses"
authors: ["Lawrence Chan", "Adrià Garriga-Alonso", "Nicholas Goldowsky-Dill", "Ryan Greenblatt", "Jenny Nitishinskaya", "Ansh Radhakrishnan", "Buck Shlegeris", "Nate Thomas"]
year: 2022
venue: "AI Alignment Forum"
url: "https://www.alignmentforum.org/posts/JvZhhzycHu2Yd57RN/causal-scrubbing-a-method-for-rigorously-testing"
aliases: [Chan et al. 2022]
summary: "Proposes causal scrubbing, a method for testing an interpretability hypothesis by recursively replacing every activation that the hypothesis says does not matter with the activation of a resampled input."
review: draft
---

## What it shows

- An interpretability hypothesis is formalized as a tuple `h = (G, I, c)`: a computational graph `G` extensionally equal to the behaviour `f` being explained, a second, human-interpretable computational graph `I`, and a correspondence `c` from the nodes of `I` to the nodes of `G` that is an injective graph homomorphism (Section 2, Setup).
- The scrubbing algorithm reads the hypothesis as an "intervention blacklist": whenever an activation must be computed, the algorithm replaces it with the activation of a node of `G` reached by recursively sampling, for every parent the hypothesis calls important, a new datum that agrees with the reference datum on the corresponding node of `I`, and, for every parent the hypothesis calls unimportant, the activation on one shared random datum (Section 3.2, Pseudocode).
- The expectation of the behaviour over samples of this algorithm, the scrubbed expectation, is proposed as a proxy for the faithfulness of the hypothesis: if the hypothesis is (reasonably) accurate the replacements should not alter the loss, so the scrubbed expectation should be close to the expectation of the behaviour under the data distribution (Section 3).
- Resampling ablation is argued to be the most direct way to translate the claim that a component's activations "aren't encoding any information that's relevant to this subtask": zero and mean ablation take the model off distribution in an unprincipled manner, can have unpredictable effects on measured performance, and remove variation the model might depend on (Section 4; the appendix post, Section 3).
- On a small transformer trained to classify sequences of parentheses as balanced or unbalanced, the post's three claims about the mechanism hold "reasonably, but not completely": the share of the loss recovered falls from 93% for the first claim to 72% when all three are tested together, which the post reads as the hypothesis being subtly incorrect in several ways (Section 5.1; the results post).
- On induction heads in a two-layer attention-only model trained on OpenWebText, a naive hypothesis of the kind the induction heads paper describes recovers only 35% of the loss difference left by running the heads on a different sequence, and four rounds of refinement guided by the scrubbed expectation raise it to 86% (a bonus fifth refinement reaches 89%) (Section 5.2; the results post).
- The appendix post proves that the joint distribution of the scrubbed inputs to every node equals the product distribution of the consistent inputs (Lemma 1), and that the joint distribution of the top-level scrubbed inputs is the maximum-entropy distribution on `X^n` subject to that constraint (Theorem 2).

## Limits

The post states its own limitations in its Section 7. Causal scrubbing only allows activation replacements that are perfectly permissible by the hypothesis, so it cannot test a claim about a continuous feature by an approximately equal swap; it can only propose tests constructible from the data given to it, so a hypothesis about inputs with a property no datum has cannot be tested; and it cannot distinguish two features that are perfectly correlated on the dataset, since they induce the same equivalence classes. The post also gives two concrete cases where scrubbing does not reject an importantly false or incomplete hypothesis: a hypothesis that ignores inhibitory circuits which are purely harmful on inputs where the heuristic they inhibit applies, so that scrubbing on random inputs does not surface the harm and overestimates the heuristic's contribution; and independent resampling of correlated terms, which reduces variance and can make a hypothesis look more accurate than it is. The authors propose adversarial validation, in which an adversary modifies the hypothesis where it affects the scrubbed behaviour most, as a way to address these failures, and note that in practice they accept hypotheses that fail to perfectly preserve performance even though the algorithm only allows perfectly permissible swaps, which they call "an inconsistency in our current approach".

The two applications are on small models: a transformer on a synthetic paren task and a two-layer attention-only model on OpenWebText, and the post describes the work as demonstrating the method on simple settings, with scalability to larger models left as an expectation rather than a result.