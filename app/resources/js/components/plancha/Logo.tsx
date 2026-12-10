/** Logo de la plancha: cuadrado de tinta con trama roja de amenaza alta. */
export function Logo({ tam = 22 }: { tam?: number }) {
    return (
        <svg width={tam} height={tam} viewBox="0 0 22 22" aria-hidden="true">
            <rect x="1" y="1" width="20" height="20" fill="none" stroke="#15191e" strokeWidth="1.5" />
            <path d="M1 13L13 1M1 21L21 1M9 21L21 9" stroke="#a61b1b" strokeWidth="1.5" />
        </svg>
    );
}
