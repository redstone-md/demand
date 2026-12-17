import { Cta } from "@/components/site/landing/cta";
import { Features } from "@/components/site/landing/features";
import { Hero } from "@/components/site/landing/hero";
import { Sources } from "@/components/site/landing/sources";

export default function Home() {
  return (
    <>
      <Hero />
      <Features />
      <Sources />
      <Cta />
    </>
  );
}
