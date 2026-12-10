/** Esquema ilustrativo de zonas, cauces y vías: decorativo, sin datos reales. */
export default function BocetoZonas() {
    return (
        <svg
            className="ing-mapa"
            viewBox="0 0 800 900"
            preserveAspectRatio="xMidYMid slice"
            aria-hidden="true"
            focusable="false"
        >
            <rect width="800" height="900" fill="var(--mapa-fondo)" />
            <g stroke="#ffffff" strokeWidth="3" fill="none">
                <path d="M0 140 L800 90" />
                <path d="M0 300 L800 250" />
                <path d="M0 470 L800 430" />
                <path d="M0 640 L800 610" />
                <path d="M0 800 L800 780" />
                <path d="M150 0 L210 900" />
                <path d="M330 0 L370 900" />
                <path d="M520 0 L540 900" />
                <path d="M690 0 L680 900" />
            </g>
            <path d="M760 -20 C700 160 780 300 700 440 C620 580 720 720 640 920 L900 920 L900 -20Z" fill="#0284c733" />
            <g strokeWidth="1.5">
                <path
                    d="M90 380 L250 330 L330 420 L300 560 L150 590 L70 500Z"
                    fill="var(--z-alta-f)"
                    stroke="var(--z-alta-b)"
                />
                <path
                    d="M420 160 L560 120 L640 210 L600 330 L460 340 L400 260Z"
                    fill="var(--z-media-f)"
                    stroke="var(--z-media-b)"
                />
                <path
                    d="M380 600 L520 560 L620 640 L580 780 L430 790 L360 700Z"
                    fill="var(--z-alta-f)"
                    stroke="var(--z-alta-b)"
                />
                <path
                    d="M120 690 L250 660 L300 760 L220 850 L100 820Z"
                    fill="var(--z-media-f)"
                    stroke="var(--z-media-b)"
                />
                <path
                    d="M210 90 L320 70 L350 170 L260 210 L190 170Z"
                    fill="var(--z-media-f)"
                    stroke="var(--z-media-b)"
                />
            </g>
            <g stroke="var(--color-cauce)" strokeWidth="2.5" fill="none" strokeLinecap="round">
                <path d="M0 520 C120 470 220 500 300 470 C400 430 470 470 560 430 C620 400 660 420 710 400" />
                <path d="M260 0 C280 120 380 200 470 250 C540 290 600 330 700 330" />
                <path d="M200 900 C260 800 350 760 440 700 C520 650 600 640 660 600" />
            </g>
        </svg>
    );
}
