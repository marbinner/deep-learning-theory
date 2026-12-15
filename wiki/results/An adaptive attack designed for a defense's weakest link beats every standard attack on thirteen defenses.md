---
type: result
summary: On thirteen defenses published at ICLR, ICML and NeurIPS, adaptive attacks designed for each defense circumvented every one of them; one detector fell from 30% to 11% robust accuracy at a 5% false-positive rate.
rigor: empirical
provenance: published
source: "[[tramer2020adaptive]]"
locator: "Sections 3 to 17; Section 18"
assumes: ["[[Inputs in the unit box]]", "[[Adversarial training]]"]
unreported: [target, initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

[[tramer2020adaptive]] take thirteen defenses recently published at ICLR, ICML and NeurIPS, each of which reported robustness against standard attacks and in several cases against an adaptive attack, and circumvent every one of them, each under the threat model its paper claimed robustness under (the paper's footnote: in all cases $\ell_p$ norms for various $p \geq 0$). For each defense the paper works out how the defense computes its output, reads its source for reasons it might still be vulnerable, and builds an adaptive attack — an improved loss function on which gradient descent succeeds, a method of minimizing it, and repeated attempts as new insights emerge; the paper's own summary is that the attacks are often simple, that complex defenses have only a small number of important components, and that no single attack strategy would have sufficed for all defenses. The paper reports the numbers it measures: a detector falls from $30$ per cent to $11$ per cent robust accuracy at a $5$ per cent false-positive rate, a generative classifier from $55$ per cent to $37$ per cent, and the mixup defense to $43.9$ per cent, which the paper notes is very close to the $42.5$ per cent of its base model without the defense; the other defenses are brought to accuracies below those. AutoAttack, the state-of-the-art automated attack at the time, evaluates four of the same defenses, and in two cases only partially succeeds where the authors' adaptive attacks break the defense completely.

```quote
However,
we find that despite the presence of an adaptive attack evaluation, all
thirteen defenses we analyzed could be circumvented
with improved attacks.
```

## Remarks

- **What it says about the conjecture.** Nothing directly: the paper never mentions the conjecture or compares first-order adversaries. What the paper says about its attacks is that each defense's attack is designed for it — the adaptive attacks cannot be automated and always require careful and appropriate tuning to a given defense — and that no single strategy would have sufficed for all defenses. The connection between this and [[No first-order adversary beats projected gradient descent]] is this note's reading, not the paper's: the conjecture compares adversaries on a fixed loss, and a defense evaluation that runs one attack, however careful, may measure the attack and not the defense.
- **The one number that looks like a counterexample and is not.** On the defense of Section 17, PGD on the cross-entropy loss succeeds $8.5$ per cent of the time at $\varepsilon = 0.1$ and PGD on the logit margin loss over $32$ per cent. The authors trace the gap to the defense's own implementation of PGD, which omits the sign of the gradient and so does not normalize it; the cross-entropy gradient varies by orders of magnitude across inputs while the margin loss gradient does not. The paper's own word for the gap is "artifact": the logit margin loss is superior to cross-entropy only because of the missing sign operator.
- **Where it holds.** The thirteen defenses are evaluated under the threat model each paper claimed robustness under, with image classifiers on MNIST and CIFAR-10 for most, plus an automatic-speech-recognition detector on raw waveforms and an ImageNet classifier. Its measurements are success rates and accuracies, not values of the loss at the maxima the attacks reach, and the paper's own conclusion warns against copying its attacks as templates: for any attack a non-robust defense can be built that stops it.