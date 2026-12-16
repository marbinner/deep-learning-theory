---
type: open-problem
summary: "When do two minimal circuits agree on every single-component intervention but disagree on a joint intervention, and how many tests distinguish them?"
home: "[[Open problems]]"
prerequisites: ["[[Circuit]]", "[[Activation patching (definition)]]"]
status: open
review: draft
---

> [!open]
> When two minimal circuits of a trained network agree on every single-component intervention but disagree on a joint intervention, what features of the network and the intervention family allow this, and how many joint tests are needed to distinguish the two circuits?

## The question

A [[Circuit|circuit]] explanation is a subgraph of a network's computational graph together with a claim about the algorithm it implements. The question asks when two circuit explanations agree on every intervention that changes one component at a time, yet disagree when two or more components are changed jointly, and how many tests of the latter kind are required to tell them apart. The question is the one planned on [[Open problems]] under Circuits and causal explanations; no paper states it as a precise conjecture.

The notion of uniqueness behind the question is [[meloux2025everything]]'s [[Identifiability of an explanation]]: a strategy is identifiable when its fixed standards of validity admit only one explanation, and not identifiable when two incompatible explanations both pass.

![[Identifiability of an explanation]]

What a precise statement would need, and no source fixes:

- **What is compared.** The question does not fix whether the two objects are subgraphs, interpretations of a subgraph, or readout functions on a chart, nor which criterion of minimality (faithfulness, circuit error, or inclusion of components) they satisfy.
- **What "agree on every single-component intervention" means.** Agreement can mean equal readout on every state that patching one site can reach, equal effect of every single-component patch on a fixed prompt distribution, or equal causal effect on a metric for every donor prompt. These are different requirements, and a finite set of tests is not the same as the whole reachable set.
- **What a joint intervention is.** Patching two sites at once, holding one site clamped while another is patched, and executing a full two-by-two set of corners differ, as do the donor prompts and interpolation coefficients used to set the states. The source of the disagreement may be the network's edge, the readout, or the choice of chart and intervention range.
- **What "how many tests" counts.** The answer could be a minimum number of joint intervention states, a minimum number of donor–coefficient pairs, an adaptive decision tree, or a number that depends on the number of sites and the degree of the hypothesis class. No source states such a count for two minimal circuits.

## What is known

The known results come from two separate lines of work: [[meloux2025everything]] enumerates explanations in small networks, and [[kadu2026what]] gives a geometry of what a family of patching interventions can distinguish at all.

### Enumeration shows non-identifiability in small networks

[[meloux2025everything]] tests both mechanistic interpretability strategies on multilayer perceptrons small enough to enumerate candidate explanations, first on XOR and then across hidden widths and numbers of target Boolean gates. The explanations counted are Boolean formula parse trees and logic gates, and the criteria are circuit error for circuits, mapping consistency for interpretations, and intervention interchange accuracy for mappings.

![[Many incompatible explanations exist in a small XOR network]]

![[Computational abstractions grow with the width of Boolean-gate MLPs]]

These results establish that the criteria of mechanistic interpretability do not single out a unique circuit, interpretation, algorithm or location in these toy networks, and that the number of explanations grows with the width of the network in the tested range. The networks are small multilayer perceptrons on Boolean functions, and the source says whether the issues persist in large language models remains unsettled: if they disappear at larger scales, why must be demonstrated (Section 5.4).

### Reachable-state geometry makes single-site blindness exact on idealised slices

[[kadu2026what]] turns the question of what an intervention family can distinguish into a statement about the geometry of the states it reaches, before any readout is scored. The building blocks are a chart of site outputs, an intervention family and its reachable set, a mechanism class of readout hypotheses, and the blind space of hypotheses that vanish on every reachable state.

![[Patching chart]]

![[Blind space]]

A two-site single-site patching family visits only two arms: a pinned arm on which one coordinate is held at its clean value, and a recompute arm on which one site is patched while the other recomputes. On an idealised affine edge, the product of the pinned-branch factor and the edge relation vanishes on both arms, so it is a nonzero blind polynomial of degree 2: two readout hypotheses that differ by a multiple of it agree on every single-site state and disagree at joint states. The operator on the edge determines where blindness starts.

![[Operator-slice theorem for single-site patching]]

![[Softmax and gated edges have no finite-degree blind polynomial]]

For more than two sites, the source bounds how much of a polynomial class the single-site arms constrain. The bound is attained on affine arms, and on those arms a joint product grid with at least four distinct values on each axis resolves the whole cubic class.

![[Restriction-rank bound for polynomial single-site arms]]

When a two-site slice has an irreducible polynomial recompute branch, single-site patching is blind to differences in a polynomial multiple of the pinned-branch factor times the relation, and blindness starts at one plus the degree of the relation; for an affine edge the onset is 2, for RMSNorm and LayerNorm slices it is 5, and for two-key softmax and sigmoid-gated linear-attention slices the blind space is zero at every finite degree. For k polynomial arms at degree 3, single-site evidence leaves 30.0% of the class at two sites and 71.4% at five, and a joint product grid with four values per axis resolves the cubic class. The results concern idealised slices and polynomial arms in chosen coordinates, and say nothing about whether a full transformer has exactly blind mechanisms (Remark 4).

### In trained models single-site patching is not exactly blind but constrains some interactions weakly

In 185 screened captures from GPT-2 small, Qwen3-8B and Qwen3.5-9B, the tested mechanism class is cubic polynomials in one coordinate per site. Here both the recompute single-site design and the matched joint design have full numerical rank, so neither is exactly blind to any direction. The edge-predicted interaction is nevertheless much less visible on single-site states than on joint states.

![[Joint patching makes edge interactions more visible than single-site patching]]

This is a post hoc re-analysis of captures that share prompts and tasks, with a sparse joint design and one coordinate per site, and the source makes no population claim. It moves from idealised edges to recorded activations, where the practical issue is weak evidence rather than exact blindness (Section 4).

### A direct test executes the missing corners on an IOI head pair

To test directly whether a head's measured effect carries over when another head changes, the source executes the two interventions that single-site activation patching omits, forming a four-point transport contrast. The contrast is zero for any readout that adds the two sites' effects separately. On the S-Inhibition to Name Mover edge of indirect object identification in GPT-2 small, with the Name Mover's output forced, the contrast is small in the exploratory captures.

![[Name Mover effect changes by a small fraction of its typical size under S-Inhibition change]]

A preregistered replication on fresh prompts met both registered smallness criteria in all 8 templates.

![[Preregistered replication finds small transport contrast on fresh IOI prompts]]

The source treats the transport result as exploratory as a whole: the analysis of the first captures was chosen after seeing the data, the design forces the Name Mover's output and so does not test the query pathway, and the comparison with heads that have no claimed IOI role is unresolved because most control contrasts did not clear the float32 floor (Section 5). The contrast executes the joint corners that single-site patching omits in this one head pair.

## What a solution would have to show

- **A precise pair of explanations and a minimality criterion.** The statement must say whether the two objects are subgraphs, algorithms with mappings, or functions on a chart, and which minimality criterion they both satisfy: for example, faithfulness and minimality by inclusion of components on a fixed task and prompt distribution, or minimal circuit error. It must also say what counts as disagreeing on a joint intervention: a different readout change, a different effect of dropping a component, or a different algorithm outside the chart.
- **A characterization of single-site agreement with joint disagreement.** For a stated class of networks, charts and intervention families, a proof should give conditions under which two minimal explanations agree on every single-component intervention and differ on a joint intervention. In the language of reachable-state geometry, the two explanations must differ by a direction in the blind space of the single-component family on the chosen mechanism class, or by a difference that the single-component states constrain only weakly if the question is approximate.
- **A test count, with lower and upper bounds.** The second part of the question asks how many tests distinguish the two explanations. A solution should state what a test is — one joint intervention state, one donor–coefficient pair, or one prompt — and give a number, function of the number of sites and the degree of the class, that separates every pair the single-site family leaves unresolved, together with a lower bound showing that fewer tests cannot. [[kadu2026what]] gives a joint product grid with at least four values per axis for the degree-3 class and a four-point transport contrast for one head pair.
- **A setting beyond idealised slices and one chart.** The exact theorems cover idealised two-site slices and polynomial arms in chosen coordinates; the trained-model results use one coordinate per site, a sparse joint design, post hoc analysis and a single head pair, and the transport result is exploratory.
- **An empirical protocol that separates the explanations.** An experiment would have to find or construct two candidate minimal circuits that pass the same single-component tests, then test them on joint interventions chosen before seeing the readout, with a preregistered decision rule, a measured numerical floor and controls matched in depth and role. It should report the number of tests executed, the effect sizes and the fraction of candidate pairs distinguished, on more than one seed, prompt template and model.

## Approaches tried

- **Exhaustive enumeration of explanations in toy networks** ([[meloux2025everything]]). Train small multilayer perceptrons on Boolean functions, enumerate all circuits exhaustively and search interpretations and mappings extensively for the where-then-what strategy, test a bounded set of candidate algorithms (two in the XOR example, and 56 depth-3 formulas in the algorithm search) and search mappings for the what-then-where strategy, and count perfect explanations under circuit error, mapping consistency and intervention interchange accuracy. This went as far as showing non-identifiability in XOR, across hidden widths 2 to 5, across numbers of target gates up to 6, and in a reduced MNIST model, with counts growing from 38 to 910,000 circuit interpretations and from 8 to 3,700 minimal mappings as width grows from 2 to 5. It stopped at small networks and Boolean or binary tasks, and no test count is derived.
- **Reachable-state geometry and the blind space** ([[kadu2026what]]). Define the blind space and the resolving preorder on a chart, prove the operator-slice theorem and the restriction-rank bound for idealised two-site slices and polynomial arms, and use the geometry to say what an intervention family can distinguish before any readout is scored. This went as far as exact onset degrees 2, 5 and infinity for affine, normalisation and softmax or gated edges, a blind-space share of 30.0% to 71.4% at degree 3 with two to five sites, and a joint product grid that resolves the cubic class. It stopped at idealised slices and polynomial arms in chosen coordinates, and its exact results do not concern whether a full transformer has exactly blind mechanisms.
- **Post hoc geometric audit of trained-model captures** ([[kadu2026what]]). Record the intervention states of 185 two-site captures from GPT-2 small, Qwen3-8B and Qwen3.5-9B on five tasks, project each site to one whitened coordinate, and compare the held-out energy of the edge-predicted interaction on single-site and joint states. This went as far as finding a joint-to-single-site energy ratio above ten in 171 of 185 captures, and above the 95th percentile of 200 random directions in 180 of 185, while both designs had full numerical rank. It stopped at a post hoc re-analysis with one coordinate per site, a sparse joint design, shared prompts and tasks, no population claim, and no comparison of two minimal circuits.
- **The four-point transport contrast on IOI** ([[kadu2026what]]). Execute the single-site arms, the clamped arm and 256 joint states on the S-Inhibition to Name Mover edge of GPT-2 small with the Name Mover's output forced, and compare the transport contrast with the Name Mover's swing and typical effect. This went as far as a median root-mean-square contrast of 0.00709 logits, 2.62% of the typical effect, and a preregistered replication on 24 fresh prompts that met both smallness criteria in 8 of 8 templates. It stopped at one edge in one model, an exploratory first analysis, an unresolved comparison with control heads, a design that does not test the query pathway, and no statement about how many tests separate two minimal circuits.
