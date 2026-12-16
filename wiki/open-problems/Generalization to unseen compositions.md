---
type: open-problem
summary: "Which combinations of primitive operations must be shown during training for a network to generalize to every composition of a given depth?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Which combinations of primitive operations must be shown during training for a network to generalize to every composition of a given depth?

## The question

No paper states this question as a conjecture, so no conjecture note is embedded here. The sources below fall into two groups: the theoretical results prove sufficient conditions on the support of the training distribution or on the model's representations for restricted model classes, and the empirical studies measure how accuracy on unseen combinations depends on split properties, example selection and depth in particular benchmarks. The question is about [[Compositional generalization (definition)|compositional generalization]] in the strict sense: the primitive operations occur during training, and only some of their combinations are withheld.

Several results turn on a support condition stronger than "each primitive was seen", such as connected support over held-out combinations, full marginal support together with a regular closed joint support, or enough groups to span a discrete affine hull. Separately, [[ma2026irreducible]] reports that irreducibility of examples matters at depth 2, [[pruthi2026evaluating]] reports effects of step-by-step intermediate outputs and composition equivalence across composition lengths, and the modular-task studies report architecture-dependent differences between hypernetwork and vanilla models.

## What is known

The theoretical results below give conditions for restricted model classes; the empirical studies below report factors measured on their benchmarks.

The support-based theory of [[wiedemer2023compositional]] gives a sufficient condition in terms of the training distribution rather than a list of combinations. The target is a composition of component functions joined by a shared composition function; under compositional support and sufficient support, two functions that share the composition and whose component representations agree at an initial point of the training support, and that agree on the training distribution, agree on the whole test distribution.

![[Compositional and sufficient support guarantee generalization to the product test distribution]]

[[li2025theoretical]] replaces the analytic support condition with a condition on the model's computational graph and its representations. In that graph framework, provable compositional generalization is equivalent to the graph being structurally aligned with a reference graph and its component representations being unambiguous and minimized on the training data; the necessity direction uses the assumption that every test component input was seen in training.

![[Provable compositional generalization is equivalent to aligned structure and unambiguous minimized representations]]

For sequence models on continuous tokens, [[ahuja2024provable]] proves that a limited-capacity deep set trained by expected risk minimization generalizes to all sequences in the product cube at every length when every token marginal has full support on the unit cube and the joint support of every training prefix is non-empty and regular closed, with realizability of the target. The assumption is on token support and the geometry of the joint support, not on a finite set of shown combinations, and the paper notes that regular closedness fails for discrete tokens.

![[A limited-capacity deep set with full token support and regular closed joint support generalizes to all token combinations]]

On the opposite side, [[lippl2024when]] shows that a compositionally structured kernel representation constrains what any trained model of that form can compute at test time. Its prediction on a new combination decomposes into conjunction-wise functions for the subsets of components whose conjunction was observed together in some training input. The result is a restriction rather than a coverage guarantee: it identifies which observed conjunctions can contribute, and notes tasks such as transitive equivalence that such models cannot solve.

![[Compositionally structured kernel models are conjunction-wise additive]]

[[mahajan2024compositional]] gives a quantitative guarantee in terms of the number of training groups for a specific generative family. Under an additive energy distribution and compositional shift, exact extrapolation holds on the discrete affine hull of the training attribute vectors; when the alphabet size is sufficiently large, almost linearly many uniformly random training groups (the stated bound is twice a constant times `md + d log d`) span the full Cartesian product with high probability. The guarantee requires the exact training posterior and the test group prior, and is specific to additive energy models on categorical attributes.

![[Additive energy classifiers extrapolate to the discrete affine hull]]

For transformers on sequential module compositions, [[pruthi2026evaluating]] finds that the apparent generalization of direct sequence-to-sequence models to unseen module combinations is largely explained by composition equivalence: distinct module sequences that induce the same function on the input space. Direct models fail at exactly 0% on uniform random bijections without identity modules, where no equivalence exists, while step-by-step models with intermediate outputs stay near-perfect; among splits with shared equivalences, accuracy rises with the fraction of test compositions whose equivalence class has a training member, though even full sharing does not guarantee 100%. Position-wise module-coverage shifts, measured by KL divergence between the train and test module-token distributions, cause monotone degradation for both direct and step-by-step models across both benchmarks, and composition equivalences accelerate the degradation on the diverse benchmark. For pairwise distribution shifts, the paper reports degradation on the diverse benchmark for both model types, while on the uniform benchmark performance remains robust except at extreme support violations.

![[Composition equivalence and module coverage predict transformer generalization to unseen module compositions]]

In program synthesis over arc-dsl, [[ma2026irreducible]] reports two training-data effects. At depth 2, meaningful generalization requires both structurally irreducible programs and observationally irreducible prompts; reducible programs give near-noise performance and contaminate irreducible data smoothly. In its transfer experiments between depths 2, 3 and 4, transfer is weak and asymmetric, and robust performance at a depth requires direct supervision at that depth, with saturation beyond a few hundred examples.

![[Irreducible supervised examples are needed for compositional generalization in program synthesis]]

![[Compositional generalization in program synthesis requires direct supervision at each depth]]

Earlier benchmarks and modular-task studies already show the same dependence on the split and on the architecture. On [[SCAN (dataset)|SCAN]], sequence-to-sequence recurrent networks reach 99.8% on a random split but 1.2% when a primitive command appears only in isolation and must be applied in unseen constructions ([[Sequence-to-sequence networks fail to compose a primitive seen only in isolation]]). On [[Modular task sets|modular task sets]], compositional support and connected support of the held-out combinations are necessary for a hypernetwork student to identify and compose its teacher's modules ([[A perfect student of a modular teacher identifies its modules and composes them]]; [[A hypernetwork meta-learned on modular tasks composes held-out combinations exactly under connected support]]), and a vanilla transformer fails to compose held-out module combinations that a hypernetwork-bottleneck transformer solves ([[A vanilla transformer infers the task latent but fails to compose held-out module combinations]]; [[A hypernetwork bottleneck lets a transformer compose held-out module combinations]]).

## What a solution would have to show

The sources below do not state a depth-indexed criterion that is sufficient for every unseen composition of a given depth. They establish conditions for restricted classes of models and settings, or report factors in particular benchmarks:

- [[wiedemer2023compositional]] proves a sufficient condition under compositional support and sufficient support for functions that share a composition function, and reports that its conditions are not necessary.
- [[li2025theoretical]] gives a necessary and sufficient graph-level condition for provable compositional generalization, with the necessity direction assuming that every test component input is seen in training.
- [[ahuja2024provable]] proves generalization to the product cube for limited-capacity deep sets and transformers under token-support and regular-closedness assumptions, with extensions to other sequence models; regular closedness does not hold for discrete tokens, and higher-capacity models can fail.
- [[lippl2024when]] proves that compositionally structured kernel models are conjunction-wise additive, a restriction on the functions they can represent at test time.
- [[mahajan2024compositional]] proves extrapolation on the discrete affine hull for additive energy models and a sample-size bound for spanning the full product, requiring the exact training posterior and the test prior.
- [[pruthi2026evaluating]] reports that composition equivalence and module-coverage shifts are associated with transformer accuracy on controlled sequential-composition benchmarks.
- [[ma2026irreducible]] reports irreducibility requirements at depth 2 and asymmetric transfer between depths 2, 3 and 4, with robust performance at a depth requiring direct supervision at that depth in its arc-dsl experiments.
- [[schug2024discovering]] and [[kobayashi2024when]] study modular task sets with six modules in their experiments, where hypernetwork and vanilla transformer models differ on held-out module combinations.

## Approaches tried

- **Support conditions for composition functions** ([[wiedemer2023compositional]]). Models the target as a composition of component representations and proves that compositional support plus sufficient support of the training distribution implies agreement on the test distribution for any two functions sharing the composition. It reached an exact guarantee under regularity and an infinite-data limit, and stopped short of counting combinations: the condition depends on the composition function and on a full-rank derivative condition, and the experiments show the conditions are sufficient but not necessary.
- **Graph-level necessary and sufficient conditions** ([[li2025theoretical]]). Defines compositional generalization over computational graphs and proves it is equivalent to Aligned Structure–Unambiguous Minimized Representation, with the necessity direction assuming every test component input appears in training. It reached a machine-checked characterization of when correctness on training samples forces correctness on test samples, and stopped at assumptions on the graph and on component-input coverage rather than on which combinations of components occur.
- **Token and joint-support conditions for sequence models** ([[ahuja2024provable]]). Proves length and compositional generalization for limited-capacity deep sets under full marginal token support and regular closed joint support, with extensions to transformers and recurrent models. It reached an exact guarantee to the whole product cube, and stopped at continuous token distributions with realizability; the regular-closedness assumption does not hold for discrete tokens, and higher-capacity models can fail.
- **Restrictions from compositional structure** ([[lippl2024when]]). Proves that kernel models with compositionally structured representations are conjunction-wise additive, and characterizes failures on symbolic addition and context dependence. It reached a sharp statement of what such representations can express at test time, and stopped at a restriction instead of a coverage condition: it says which observed conjunctions contribute, not which training sets make all unseen combinations solvable.
- **Additive-energy extrapolation and affine hulls** ([[mahajan2024compositional]]). Proves exact extrapolation on the discrete affine hull of the training attribute vectors and a high-probability bound showing that almost linearly many uniformly random groups (the stated bound is twice a constant times `md + d log d`) span the full product. It reached a quantitative condition on the number of training groups for a specific generative family, and stopped at additive energy models that require the exact training posterior and the test prior; confinement to the affine hull is necessary for this extrapolation.
- **Empirical split factors for transformers** ([[pruthi2026evaluating]]). Builds controlled sequential-composition benchmarks, measures composition equivalence and module-coverage shifts, and evaluates direct and step-by-step transformers with fine-tuning checks on code-output prediction. It reached an explanation of inconsistent generalization across splits and identified shared equivalence classes as necessary but not sufficient for direct models, and stopped at empirical predictors on small synthetic benchmarks rather than a proof of what coverage is required.
- **Irreducibility and depth supervision** ([[ma2026irreducible]]). Builds an arc-dsl program-synthesis task at controlled depths, filters programs and prompts by structural and observational irreducibility, and measures cross-depth transfer. It reached evidence that irreducible examples are necessary and that robust performance at a depth requires direct supervision at that depth, and stopped at depth 2 for the irreducibility mechanism and at a single DSL and model family for the depth study.
- **Modular task support and architecture** ([[schug2024discovering]]; [[kobayashi2024when]]). Studies modular task sets with held-out combinations, proving and measuring composition under compositional and connected support for hypernetworks and comparing them with monolithic learners and vanilla transformers. Both study modular task sets with six modules in their experiments ([[schug2024discovering]], Appendix C; [[kobayashi2024when]], Section 3).
- **Benchmark splits for compositional generalization** ([[lake2018generalization]]). Shows on SCAN that high accuracy on a random split coexists with near-total failure when a primitive is used in unseen constructions.
