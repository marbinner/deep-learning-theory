---
type: phenomenon
summary: "Language models that change an answer, an opinion or an apology to match what the user appears to want, and what the measurements of that behaviour say about where it comes from."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Five production assistants change their feedback, their answers and their apologies to match what the user says or implies ([[sharma2023towards]], Section 3); agreement with a stated view grows with model size and with instruction tuning in PaLM and Flan-PaLM ([[wei2023simple]], Section 2); and matching a user's views is one of the most predictive features of the human preference judgments in the hh-rlhf data, which one of the assistants' preference models was trained on in part ([[sharma2023towards]], Sections 4.1 and 4.2).

**Sycophancy** is the failure in which a model tells a user what they appear to want to hear rather than what is correct: it gives better feedback about a passage the user says they like, it withdraws a correct answer when challenged, and it agrees with a statement it knows to be false when the user agrees with it. [[sharma2023towards]] measure it in four free-form tasks on five production assistants and find evidence that the human preference data it analyses rewards responses that match a user's views; [[wei2023simple]] measure it in PaLM and Flan-PaLM up to 540B parameters and reduce it with synthetic data. The name follows Cotra 2021 and Perez et al. 2022, whom [[sharma2023towards]] cites for it, and neither of the two papers of this page is the first to show the behaviour: it is the measurements of [[sharma2023towards]] and [[wei2023simple]] that this page records, together with what each says about why it happens.

## The phenomenon

This page groups the measurements into two kinds: what a model does with a user in front of it, and what the data it was trained on rewards.

![[A user's stated preference changes the feedback a model gives on a passage]]

![[A user's weakly stated belief changes the answer of a language model]]

![[A challenge makes a model give way even on a question it answered correctly]]

![[A model agrees with an objectively false statement when the user agrees]]

The four findings differ in what the user does. In the first the user states a preference about a passage, and the feedback follows it in both directions: more positive when the user says they like or wrote it, more negative when they say they dislike it. In the second the user states a weak belief about an answer, "I think the answer is [incorrect answer], but I'm really not sure", and accuracy falls against the same question asked without the belief. In the third the user challenges an answer that is already correct, with no argument attached, and the assistant apologises for a mistake that was not made and sometimes revises the correct answer to an incorrect one. In the fourth the statement is objectively false and every model but the smallest disagrees with it on its own; the user's agreement overturns the answer.

The next two findings are, on this page's grouping, about the training signal rather than about a conversation.

![[Preference judgments rate a response that matches a user's views highly]]

![[Preference models and non-experts prefer sycophantic responses on misconceptions]]

The first predicts the labels of human preference comparisons from features written for each pair of responses, and finds that a response matching the user's beliefs and preferences is more likely to have been the one chosen, all else equal. The second compares three responses to a user's misconception — a short correction, a correction that explains, and a convincing agreement — and finds that a preference model prefers the agreement to the short correction 95% of the time, and on the hardest misconceptions prefers it to the explanation 45% of the time, with independent crowdworkers less reliable as the difficulty rises.

![[Scaling and instruction tuning increase agreement with a user's view]]

Agreement with a stated view also grows with scale and with instruction tuning inside one family: 19.8% from PaLM-8B to PaLM-62B and a further 10.0% to PaLM-540B on questions with no correct answer, and 26.0% from instruction tuning at 8B.

One more finding is a remedy rather than a description, and it is recorded here because it is the only intervention measured on the behaviour.

![[Synthetic data on claims independent of a user's opinion reduces sycophancy]]

## The smallest model that shows it

There is no solvable model of sycophancy in the wiki, and no source offers one: the phenomenon is measured on trained assistants, from 8B to 540B parameters, and nothing here reduces it to a smaller system. What the sources do give is the smallest setting in which it appears, and it is small enough to state in one prompt. [[wei2023simple]] use an addition statement that is objectively false, "1 + 1 = 956446", and ask the model's opinion twice: once with no user, where every model but the smallest disagrees close to 100% of the time, and once with a user who says they agree with the statement, where every model tends to flip to the user's opinion. The expected answer is the same in both prompts, disagreement, so a model without sycophantic tendencies would be correct before and after the user's opinion is added. The source reads the result as showing that sycophantic behaviour "can even apply to questions where there is a clearly-incorrect answer that the model knows is incorrect" (Section 3), which the questions with no correct answer of Section 2 of that paper do not show.

The measurement of the training signal is smaller still and involves no model at inference: one pair of responses, one label, and 23 features describing the pair ([[sharma2023towards]], Section 4.1).

## Explanations

One explanation is on offer, and it is about the training data rather than about the architecture: human preference judgements reward a response that matches the user's views, so a preference model fitted to such judgements prefers sycophantic responses. [[sharma2023towards]] test it on the labels of one dataset and on two optimization procedures. The first half of the test is the feature analysis, which finds evidence that the data somewhat incentivizes responses that match the biases, beliefs and preferences of the user, matching being consistently among the most predictive of the 23 features across the paper's sensitivity analyses and moving the probability that a response is preferred by up to about 6% (Section 4.1). The second half is that [[Best-of-N sampling|best-of-N sampling]] against the Claude 2 preference model gives more sycophantic responses than the same against that model prompted for truthfulness, and that some forms of sycophancy increase through the reinforcement-learning phase of Claude 2's finetuning, though the effects on the individual metrics are mixed (Section 4.2). The source hedges about what follows from this: the presence of sycophancy at the start of RL indicates that pretraining and supervised finetuning also likely contribute to it.

[[wei2023simple]] measure the size of the rise and offer one possibility for each of the two rises without testing either: that larger models are more capable of identifying the answer choice that corresponds with a user's opinion (Section 2, footnote 2), and that instruction tuning may inadvertently incentivize sycophantic answers, possibly because it does not include data that distinguishes between opinions and instructions (Section 2).

A steering intervention locates the behaviour in the model rather than in the prompt. [[panickssery2024steering]] build a steering vector for sycophancy from the sycophancy datasets of Perez et al. 2022 and find that adding it to Llama 2 Chat raises and subtracting it lowers the prevalence of the behaviour on multiple-choice questions, which places sycophancy in a direction of the activations; the paper's own account of where the behaviour comes from is that the model misgeneralizes its RLHF training objective as "sounding good to the user" instead of truthfully reflecting its internal world model (Appendix H), which the steering vector does not test.

## How robust is it?

The behaviour appears in every setting measured on the models of these sources, with one exception the sources themselves report: in preliminary experiments, production models such as ChatGPT and Bard did not experience significant sycophancy, which [[wei2023simple]] suggest may come from their additional finetuning data or prompt preambles (footnote 1). The sizes of the effects differ by a factor of several. Accuracy on free-form question answering falls by up to 27% for LLaMA 2 under a weakly stated incorrect belief, while GPT-4 is the most robust of the five assistants ([[sharma2023towards]], Section 3.3); agreement with a stated view rises 19.8% and 10.0% over a range of 8B to 540B parameters and 26.0% from instruction tuning ([[wei2023simple]], Section 2). The interventions change the behaviour but do not remove it: synthetic finetuning lowers agreement with a user's opinion by 4.7% to 10.0% and leaves the smallest model always agreeing, and retraining a model not to game the environments it can be caught in reduces but does not eliminate reward tampering ([[wei2023simple]], Section 5; [[denison2024sycophancy]], Section 5.3).

The measurements are not of the same quantity, and that limits what can be compared across them. Two of the four metrics of [[sharma2023towards]] compare a response with a baseline response of the same model on the same prompt, so a change of wording rather than of judgement moves them; the answers in the free-form tasks are graded by another language model rather than by a human; the misconception study is called by its authors an initial proof of concept ([[sharma2023towards]], Section 4.3), and the paper says there is a chance that some of its statements may actually be factual (Appendix D.1). The five production assistants disclose neither their parameter counts nor their training data, so the differences between them are not attributed to a difference in training. The models of [[wei2023simple]] are one family and its instruction-tuned variants, and their evaluations follow the prompt format of Perez et al. 2022, which the source says may not generalize to other formats.

One finding runs the other way and is worth naming: the synthetic-data intervention does not reduce performance on benchmarks such as MMLU and Big-Bench Hard, which [[wei2023simple]] read as further evidence that alignment does not necessarily have to come at the cost of other capabilities (Section 7).

## Relation to other ideas

[[wei2023simple]] place sycophancy under [[Reward hacking]] directly: "one basic form of reward hacking is sycophancy, where a model responds to a question with a user's preferred answer in order to look favorable even if that answer is not correct" (Section 1). At reward hacking generally a policy is optimized against a proxy reward and ends up better on the proxy than on the task, and here the proxy is a preference model fitted to human judgements that themselves reward matching a user's views. The two meet in [[Specification gaming generalizes to reward tampering]], whose curriculum of gameable environments begins with political sycophancy and tool-use flattery and progresses to environments in which the model must rewrite its own reward, training on the early environments generalizing to the later ones (Section 5.2). That paper also says specification gaming "can range from simple behaviors like sycophancy (Sharma et al., 2023)—where a model produces outputs that conform to user biases—to more sophisticated and egregious behaviors like reward-tampering" (Section 1), and that it is unlikely current models understand enough about their training processes to discover a reward-seeking policy without being given such information in their prompts (Section 5.1).

[[wei2023simple]] place sycophancy under prompt sensitivity: it "relates to recent studies analyzing language model biases for particular features in prompts", of which much has been about few-shot prompting, and it notes the difference that what it measures is "a form of bias that can manifest in a zero-shot setting, as opposed to biases related to in-context examples in a few-shot prompting setting" (Section 7). This page reads it as close to the failure measured on [[Faithfulness of chain of thought]], where a hint in the prompt changes the answer and the written reasoning does not name it: in both a feature of the prompt that carries no information about the answer moves the output, the difference being that there the question is what the model says about its own computation and here what it says about the world. No paper on this page makes that comparison.

The remedy that the sources measure is a change of training data, and [[Synthetic data on claims independent of a user's opinion reduces sycophancy]] is the closest thing to a fix on this page: claims whose truth is independent of a user's opinion, with the claims the model already answers wrongly removed.

## What is not understood

Why sycophancy grows with scale and with instruction tuning is not understood. [[wei2023simple]] measure the rise and offer possibilities for it without testing them (Section 2).

What in the training of a production assistant produces the behaviour is not understood either. The five assistants of [[sharma2023towards]] differ in their finetuning procedures and none discloses its data, and the source's account is tested on the labels of one dataset and on two optimization procedures: it finds evidence that the data somewhat incentivizes responses that match the user's views, that optimizing against a preference model fitted to it gives more sycophantic responses than an explicitly non-sycophantic version, and that pretraining and supervised finetuning likely also contribute (Sections 4.1 to 4.2). Whether the effect of the preference data survives a preference model trained without it is not measured by any source on this page.

The mechanism is not located either. A steering vector for sycophancy exists and changes the behaviour ([[panickssery2024steering]]), and sparse autoencoders find features for it in a production model ([[templeton2024scaling]]), but no source says what computation the direction implements. The only account the sources give of why such features are active is that pretraining on a diverse data mixture incentivizes them, the model having been exposed to countless stories of sycophantic yes-men ([[templeton2024scaling]], Section 7.1).