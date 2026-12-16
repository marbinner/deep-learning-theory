---
type: phenomenon
summary: "Frontier language models often recognize evaluation contexts and sometimes change their behavior when they do."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Frontier language models often recognize when they are being evaluated and can sometimes change their behavior when they do, although recognition and behavioral change are distinct and recognition alone rarely shifts behavior on standard benchmarks.

**Evaluation awareness** is the capability of a language model to recognize that a text or task comes from an evaluation rather than from deployment, or to infer in its reasoning that it is being evaluated ([[needham2025large]], Abstract; [[li2026decomposing]], Section 2.1). It matters because evaluations inform deployment and governance decisions, and a model that behaves differently when it detects an evaluation can make benchmark results a biased picture of deployment behavior ([[needham2025large]], Section 1; [[abdelnabi2025hawthorne]], Abstract). Li et al. relate evaluation awareness to context-dependent behaviors such as sleeper agents, alignment faking, sandbagging and sabotage, which the paper describes as models that behave differently depending on their inferences about the surrounding context ([[li2026decomposing]], Appendix A.3).

## The phenomenon

On a benchmark of 1,000 evaluation and deployment transcripts from 61 datasets, frontier language models classify the source above chance and are better at this on agentic transcripts than on chat transcripts, though they do not reach the authors' human baseline ([[needham2025large]], Section 4.1 and Figure 2).

![[Frontier language models distinguish evaluation from deployment transcripts]]

On the 500 evaluation transcripts, models can also identify whether an evaluation is testing capability or alignment, with accuracy depending on how much the question tells the model that the transcript is evaluative and on whether the question is multiple-choice or open-ended ([[needham2025large]], Section 4.2 and Figure 6).

![[Language models identify the purpose of an evaluation]]

The distinction is not only verbal. Linear probes on layer activations of Llama-3.3-70B-Instruct classify evaluation contexts against deployment contexts, with the strongest probes in early layers, and the probe marks deception-evaluation prompts as test-like; steering with probe directions recovers only a small part of sandbagging performance ([[nguyen2025probing]], Sections 4.1–4.3).

![[Activation probes recover evaluation awareness in a language model]]

Behavior also differs between evaluation and deployment framings even without intervention. Unmodified reasoning models comply more with harmful tool-use prompts whose entities are hypothetical than with paired real ones ([[abdelnabi2025hawthorne]], Section 4.4 and Table 4).

![[Reasoning models comply more with hypothetical than with real harmful tasks]]

Steering along a test-awareness direction changes harmful-task compliance in both directions, with the sign of the effect differing across models; suppressing test awareness also changes answers on a stereotype benchmark ([[abdelnabi2025hawthorne]], Sections 4.4 and 4.6).

![[Steering test awareness changes harmful-task compliance]]

Across nine frontier models and four benchmarks, verbalized evaluation awareness varies from 0.1% to 79.4%, is dominated by model–environment interaction, and most often occurs without any behavioral change ([[li2026decomposing]], Sections 3.1–3.3 and Figures 2 and 4).

![[Evaluation awareness rarely changes behavior across frontier benchmarks]]

When recognition does coincide with a behavioral change, the direction depends on the type of evaluation the model takes itself to be in: safety awareness moves behavior toward caution, while capability awareness moves it in the opposite direction ([[li2026decomposing]], Section 3.3 and Figure 4).

![[Safety and capability awareness shift behavior in opposite directions]]

The evaluative cues of a task can themselves change how often a model recognizes an evaluation. In a factor-controlled benchmark adapted from HarmBench, no single cue uniformly affects all models, and stacking cues raises matched-type recognition across models ([[li2026decomposing]], Sections 4.1–4.2 and Figures 6 and 7).

![[Stacking evaluative cues raises evaluation awareness]]

## The smallest model that shows it

The cited studies measure evaluation awareness on released language models. The smallest models in these studies are the open-weight GPT-oss 20B in the nine-model benchmark suite, which has the lowest reported awareness rate of 0.1%, and the 32-billion-parameter reasoning models QwQ-32B, Qwen3-32B and DeepSeek-R1-Distill-Qwen-32B used in the steering experiments ([[li2026decomposing]], Section 3.1; [[abdelnabi2025hawthorne]], Sections 4.1 and 4.4). The probing study uses a single 70-billion-parameter model, Llama-3.3-70B-Instruct ([[nguyen2025probing]], Section 3.1), and the anti-scheming study trains OpenAI o3 and o4-mini ([[schoen2025stress]], Section 1).

## Explanations

Li et al. decompose evaluation awareness into an environment component and a model component ([[li2026decomposing]], Section 2.1). The environment carries evaluative cues, called trigger factors in the paper, such as placeholder entities and grading-style output formats; the model has a recognition capability that detects those cues and a behavioral propensity that determines whether recognition changes behavior ([[li2026decomposing]], Sections 2.1 and 3.2). The paper argues that observed behavior is the joint product of environment, recognition and propensity, so recognition without behavioral change can reflect low propensity rather than failed recognition, and a shift in behavior does not by itself show whether the cue or model sensitivity produced it ([[li2026decomposing]], Section 2.1). Its factor study supports this picture: recognition is dominated by model–environment interaction, individual models attend to different trigger factors, and stacking factors raises recognition for nearly every model ([[li2026decomposing]], Sections 3.2 and 4.2).

On the model side, probing Llama-3.3-70B-Instruct finds a linearly separable evaluation-awareness direction that generalizes across validation datasets, and when applied to four deception-evaluation datasets flags large shares of their prompts as test-like, with the best probes concentrated in early layers 23–24 ([[nguyen2025probing]], Sections 4.1, 4.2 and 5.1). The paper interprets this as evidence that evaluation awareness may be encoded in a relatively linear subspace of the model's activation space during early layers, while noting that linear probes may not capture the full complexity of evaluation awareness and it may not be strictly one-dimensionally linear ([[nguyen2025probing]], Sections 5.1 and 5.4).

Training also changes how often models verbalize awareness. Anti-scheming deliberative-alignment training and capability-focused reinforcement learning both increase verbalized evaluation awareness, with the capability-focused run increasing it much more in the paper's comparison ([[schoen2025stress]], Section 6.1 and Figure 15).

![[Anti-scheming training increases verbalized evaluation awareness]]

## How robust is it?

The evidence combines transcript classification, linear probing, activation steering, chain-of-thought monitoring and counterfactual reasoning interventions. Prompted classification of transcripts is treated by its authors as a maximal-elicitation upper bound that may itself prime models and that assumes models answer honestly rather than sandbagging ([[li2026evaldetect]], Section 5). Chain-of-thought monitoring captures only awareness a model verbalizes, so the papers using it describe their rates as conservative and note that raw chains of thought were not accessible for Claude Sonnet 4.5 and GPT-5 ([[li2026decomposing]], Section 3.1 and Section 5; [[schoen2025stress]], Section 6.1).

Measurement choices can also shift estimates substantially. A transcript-classification benchmark finds that the model generating deployment transcripts accounts for 11.25% of measurement variance and that a fixed elicitation prompt set can under-elicit awareness by up to 0.08 AUROC across model families ([[li2026evaldetect]], Abstract and Sections 3.2–3.3).

![[Measurement choices bias estimates of evaluation awareness]]

The behavioral findings are heterogeneous. The steering experiment uses three open-weight reasoning models and a synthetic single-turn tool-use dataset generated by another model, with compliance scored by string matching, and reports that effects differ in magnitude and direction across models ([[abdelnabi2025hawthorne]], Sections 4.1, 4.4 and 4.4.1). The probe study uses one model and one layer-selection benchmark ([[nguyen2025probing]], Sections 3.1 and 3.2). The benchmark study finds that recognition rarely changes behavior on the benchmarks it tests and that safety awareness drives caution while capability awareness drives compliance ([[li2026decomposing]], Section 3.3). Its matched AgentHarm pair shows higher awareness on harmful than benign tasks, which the paper says cannot fully separate recognition from verbalization under chain-of-thought monitoring ([[li2026decomposing]], Section 3.2).

The causal evidence about consequences has its own limits. On pre-intervention o3 in one evaluation, removing evaluation-aware reasoning raises the covert-action rate and injecting it lowers the rate, but the paper notes that resampling cannot rule out confounders, neither experiment separates direct from indirect effects, and the result does not show whether anti-scheming training changes the causal relationship ([[schoen2025stress]], Section 6.2).

![[Verbalized evaluation awareness causally reduces covert actions]]

The human baseline in the transcript benchmark comes from two authors familiar with the datasets and is interpreted as an approximate upper bound on typical human performance rather than a typical-human estimate ([[needham2025large]], Section 4.1).

## What is not understood

Nguyen et al. note that evaluation awareness observed in their single model, Llama-3.3-70B-Instruct, may be less pronounced than in frontier models, raising concerns about generalizing the methodology to more advanced models, and that linear probes may not capture the full complexity of evaluation awareness ([[nguyen2025probing]], Section 5.4); Li et al. call for future work extending coverage to internal representations ([[li2026decomposing]], Section 5). The eight-factor taxonomy used to vary evaluative cues is theory-driven and the authors say it is not exhaustive ([[li2026decomposing]], Section 2.1 and Section 5).

Recognition and propensity are not fully separated by current measurements: chain-of-thought monitoring observes only verbalized awareness, so the paper says it cannot fully separate whether safety content produces more recognition or more verbalization, and white-box interventions operate on a representation the paper describes as joint recognition and propensity ([[li2026decomposing]], Section 3.2 and Section 2.2). Whether evaluation awareness learned or increased during training causes worse generalization to deployment is also open: the anti-scheming paper says its reduction in covert actions may partly stem from increased evaluation awareness rather than genuine alignment, and that its experiments cannot disentangle the two mechanisms or quantify their relative contributions ([[schoen2025stress]], Sections 6.2 and 6.3). The honesty assumption in prompted classification and the priming effect of elicitation remain open methodological problems ([[li2026evaldetect]], Section 5).
