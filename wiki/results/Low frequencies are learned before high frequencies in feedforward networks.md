---
type: result
summary: In ReLU networks trained on sums of sinusoids and on MNIST, the Fourier components at lower frequencies are fitted before those at higher frequencies.
rigor: empirical
provenance: published
source: "[[rahaman2019spectral]]"
locator: "Sections 3 and 4, Experiments 1 to 4"
uses: ["[[Frequency of a function]]", "[[Spectral error at a frequency]]"]
review: draft
---

For ReLU networks trained by gradient descent, the components of the target at lower frequencies are fitted before the components at higher frequencies. The paper reports this in three settings.

- On synthetic targets that are sums of sinusoids at frequencies 5, 10, ..., 50, sampled at 200 equally spaced points in the unit interval, the normalized Fourier amplitude at the lower frequencies rises first. This holds both when every frequency has the same amplitude and when the higher frequencies have larger amplitudes.
- On MNIST with a radial sinusoidal noise added to a binary target, the validation loss is harmed by low-frequency noise and hardly by high-frequency noise. When the noise is built from the eigenfunctions of a Gaussian RBF kernel with weights that increase with the eigenfunction index (the high-frequency end), the validation loss dips at the point where the true target has been fitted and the high-frequency noise has not.
- After training, the lower-frequency components of the network are more robust to random perturbations of its parameters than the higher-frequency components.

## Method

The synthetic network is six layers deep and 256 units wide, trained with full-batch Adam on the mean squared error for 80,000 steps. The target is sampled at 200 equally spaced points and the Fourier amplitude at each target frequency is normalized by the target amplitude, averaged over ten draws of the phases. The MNIST experiment adds a radial sinusoid of a chosen frequency and amplitude to the target and measures validation loss against the uncorrupted target; a second version uses eigenfunctions of the Gaussian RBF kernel on the MNIST inputs as the frequency basis. The perturbation experiment trains the same network on frequencies 10, 15, ..., 50 and perturbs the parameters by random directions of a given size, averaged over 100 directions.

## Remarks

The paper calls the observation the *spectral bias*. It studies full-batch training; the MNIST experiment adds noise to the target rather than to the inputs. The authors argue that the order follows from the power-law Fourier spectrum of ReLU networks and from the growth of the weights during training, which is the subject of [[The Fourier spectrum of a ReLU network decays as a power of the frequency]].