---
type: result
summary: The correlations of a random hierarchy model become detectable against sampling noise at a number of examples equal to the number of classes times a power of the number of synonyms, in the large-classes, synonyms and examples limit.
rigor: heuristic
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section III.2, Eq. (10), and Appendix C"
assumes: ["[[Random hierarchy model (definition)]]", "[[Large numbers of classes, synonyms and samples]]"]
models: ["[[Random hierarchy model]]"]
about: ["[[Random hierarchy model]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be a [[Random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$. The empirical frequency of an input patch in a class is a noisy estimate of its true frequency, and the two differ by an amount that falls with the number $n$ of training examples. In the limit of large numbers of classes, of synonyms and of training examples, the **characteristic sample size** $P_{\star}$ at which the difference between the true frequencies of two patches exceeds the noise is

$$P_{\star} = C\,q^{D},$$

obtained by balancing the size of the signal, $(q^{D}/(q v))^{-1/2}$, against the size of the sampling noise, $(n/(C q v))^{-1/2}$. The balance is computed from the statistics of the data and of the sample; no network enters the computation.

> [!notation]
> - $P_{\star}$ — the characteristic sample size: the number of training examples at which the correlations between an input patch and the label become detectable against sampling noise.

```quote
Balancing signal and noise yields the characteristic $P_{c}$ for the emergence of correlations. For large $m$, $n_{c}$ and $P$,

$$P_{c}=n_{c}m^{L},$$

(10)

which coincides with the empirical sample complexity of deep networks discussed in Section II.
```

## Derivation

The source computes the size of the signal as the relative standard deviation of the true conditional probability of a class given a patch, over realizations of the rules. Given a class, the patch at a fixed position is fixed by a sequence of $D$ choices, one per level, each among $q$ possibilities; these $q^{D}$ possibilities lead to the $q v$ distinct patches, and under the assumption that the choices are independent the relative fluctuation of the count of a patch is $(q^{D}/(q v))^{-1/2}$ in the limit of large $q$.

The size of the noise is the relative standard deviation of the empirical conditional probability over drawings of a training set of size $n$. On average only $n/(C q v)$ of the training points belong to a given class while showing a given patch, so the relative fluctuations of the empirical frequency are $(n/(C q v))^{-1/2}$.

Balancing the two, $(q^{D}/(q v))^{-1/2} = (n/(C q v))^{-1/2}$, gives $n = C q^{D}$, which is $P_{\star}$. The source computes the joint statistics of the composition rules in full in Appendix C and proves there that $P_{\star} \to C q^{D}$ as the number of classes and of synonyms grows (Eq. (25)); there the equality is a limit in the number of classes and of synonyms, not an identity.

## Remarks

- The source writes `P_c` for the characteristic sample size, `m` for the number of synonyms, `n_c` for the number of classes and `L` for the depth; this note writes $P_{\star}$, $q$, $C$ and $D$.
- The statement is filed as a derivation: it balances two estimates of the same order and keeps the leading term in the large numbers of the condition, and the main text says that its argument uses an additional independence assumption. Appendix C computes the full statistics of the rules and states the limit $P_{\star} \to C q^{D}$ as the number of classes and of synonyms grows, which is where the value comes from.
- The source states that $P_{\star}$ coincides with the sample complexity of the deep networks of Section II, which is [[Deep networks learn the random hierarchy model from polynomially many samples]].
- The statement is about the data and the sample: what the correlations are, and how many examples make them stand out against the noise. The computation of the balance names no network; the source ties the value to the setting it is stated in, a labelled training set that feeds the deep CNNs of Section II.
