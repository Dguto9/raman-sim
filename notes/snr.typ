#align(center)[== Characteristics of the Raman Process]\

$
  h        &: "Planck's constant"        &&J s\
  lambda_0 &: "Laser wavelength"         &&m\
  c        &: "Speed of light"           &&m/s\
  I_0      &: "Irradiance (energy flux)" &&J/s("cm")^2\
  sigma_R  &: "Total cross-section"      &&"cm"^2 / "molecule"\
  n        &: "Sample density"           &&"molecule"/"cm"^3\
  V        &: "Volume illuminated"       &&"cm"^3\
$

The number of Raman photons emitted from an excited area can be modeled with the following equation:
$
  (I_0 lambda_0)/(h c) "photons"/s("cm")^2\
  (I_0 lambda_0 sigma_R)/(h c) "photons"/s("molecule")\
  (I_0 lambda_0 sigma_R n)/(h c) "photons"/s("cm")^3\  
$

As a function of position in the sample, we emit
$
    P(x,y,t) = (I_0(x,y) lambda_0 sigma_R (x,y) n(x,y) V t)/(h c) "photons"
$

Let's assume that we lose some fraction $alpha$ of the signal to the optics train in the return path. The photon count reaching the sensor should be centered at
$
  
    P_alpha(x,y,t) = (I_0(x,y) lambda_0 sigma_R (x,y) n(x,y) V t)/(h c alpha) "photons"
$

Since photon arrival is a poisson process, we will model the actual photon count arriving as
$
  N(x,y,t) = "Poisson"(P_alpha(x,y,t))
$

With $N(x,y,t) ~ R(x,y,t)$, note that $E[N] = "Var"[N] = R$. We will notate $E[N(x,y,t)]$ as $mu(x,y,t)$ and $"Var"[N(x,y,t)]$ as $sigma_N (x,y,t)^2$.

