// Adapted from TailAdmin React (MIT). See LICENSE.md.
import type { SVGProps } from 'react';
type IconProps = SVGProps<SVGSVGElement>;

export function LayoutGridIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={20} height={20} viewBox="0 0 20 20" fill="none" {...props}>
            <path
                d="M3.333 4.583c0-.69.56-1.25 1.25-1.25H7.5c.69 0 1.25.56 1.25 1.25V7.5c0 .69-.56 1.25-1.25 1.25H4.583c-.69 0-1.25-.56-1.25-1.25V4.583zM3.333 12.5c0-.69.56-1.25 1.25-1.25H7.5c.69 0 1.25.56 1.25 1.25v2.917c0 .69-.56 1.25-1.25 1.25H4.583c-.69 0-1.25-.56-1.25-1.25V12.5zM11.25 4.583c0-.69.56-1.25 1.25-1.25h2.917c.69 0 1.25.56 1.25 1.25V7.5c0 .69-.56 1.25-1.25 1.25H12.5c-.69 0-1.25-.56-1.25-1.25V4.583zM11.25 12.5c0-.69.56-1.25 1.25-1.25h2.917c.69 0 1.25.56 1.25 1.25v2.917c0 .69-.56 1.25-1.25 1.25H12.5c-.69 0-1.25-.56-1.25-1.25V12.5z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function DocIcon(props: IconProps) {
    return (
        <svg width={24} height={24} viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
            <path
                fillRule="evenodd"
                clipRule="evenodd"
                d="M19.5 19.75A2.25 2.25 0 0117.25 22H6.75a2.25 2.25 0 01-2.25-2.25V9.621c0-.596.237-1.169.659-1.59l5.367-5.371A2.25 2.25 0 0112.118 2h5.132a2.25 2.25 0 012.25 2.25v15.5zm-2.25.75a.75.75 0 00.75-.75V4.25a.75.75 0 00-.75-.75h-5.002l.003 4A2.25 2.25 0 0110 9.75H6v10c0 .414.336.75.75.75h10.5zM7.06 8.25l3.689-3.691.002 2.941a.75.75 0 01-.75.75H7.059zm1.19 6.25a.75.75 0 01.75-.75h6a.75.75 0 010 1.5H9a.75.75 0 01-.75-.75zm0 3a.75.75 0 01.75-.75h3a.75.75 0 010 1.5H9a.75.75 0 01-.75-.75z"
                fill="currentColor"
            />
        </svg>
    );
}

export function LayerIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={20} height={20} viewBox="0 0 20 20" fill="none" {...props}>
            <path
                d="M4.187 11.329l-1.57.563a.481.481 0 000 .906l6.895 2.472c.316.113.66.113.975 0l6.895-2.472a.481.481 0 000-.906l-1.563-.56M9.512 4.728L2.617 7.201a.481.481 0 000 .906l6.895 2.472c.316.113.66.113.975 0l6.895-2.472a.481.481 0 000-.906l-6.895-2.472a1.444 1.444 0 00-.975 0z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function ListIcon(props: IconProps) {
    return (
        <svg width={24} height={24} viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
            <path
                fillRule="evenodd"
                clipRule="evenodd"
                d="M5.5 3.25A2.25 2.25 0 003.25 5.5v13a2.25 2.25 0 002.25 2.25h13a2.25 2.25 0 002.25-2.25v-13a2.25 2.25 0 00-2.25-2.25h-13zM4.75 5.5a.75.75 0 01.75-.75h13a.75.75 0 01.75.75v13a.75.75 0 01-.75.75h-13a.75.75 0 01-.75-.75v-13zm1.5 4.214a.75.75 0 01.75-.75h10a.75.75 0 110 1.5H7a.75.75 0 01-.75-.75zm0 4.572a.75.75 0 01.75-.75h10a.75.75 0 110 1.5H7a.75.75 0 01-.75-.75z"
                fill="currentColor"
            />
        </svg>
    );
}

export function FileImageIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={20} height={20} viewBox="0 0 20 20" fill="none" {...props}>
            <path
                d="M12.744 12.746h.005"
                strokeWidth={1.6}
                strokeLinecap="round"
                strokeLinejoin="round"
                stroke="currentColor"
            />
            <path
                d="M15.897 17.147H11.81a1.25 1.25 0 01-1.24-1.093l1.328-.772a1.25 1.25 0 011.242.017l.662.39c.792.468 1.798.36 2.474-.264l.87-.805v1.277c0 .69-.56 1.25-1.25 1.25z"
                fill="currentColor"
            />
            <path
                d="M9.581 2.404a1.25 1.25 0 00-.367.254L4.74 7.134a1.25 1.25 0 00-.366.884v8.44c0 .691.56 1.25 1.25 1.25H7.5M15.625 7.5V3.542c0-.69-.56-1.25-1.25-1.25h-4.277c-.18 0-.356.039-.517.112M4.487 7.5h3.847c.69 0 1.25-.56 1.25-1.251l-.003-3.846m2.23 14.743h4.086c.69 0 1.25-.56 1.25-1.25V14.62m-5.336 2.527c-.69 0-1.25-.56-1.25-1.25v-4.085c0-.69.56-1.25 1.25-1.25h4.086c.69 0 1.25.56 1.25 1.25v2.808m-5.336 2.527a1.25 1.25 0 01-1.24-1.093l1.328-.772a1.25 1.25 0 011.242.017l.662.39c.792.468 1.798.36 2.474-.264l.87-.805"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
                stroke="currentColor"
            />
        </svg>
    );
}

export function FolderIcon(props: IconProps) {
    return (
        <svg width={20} height={18} viewBox="0 0 20 18" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
            <path
                d="M9.05 3.9l-.6.45.6-.45zm-6.8-1.65H6.5V.75H2.25v1.5zM1.5 15V3H0v12h1.5zm16.25.75H2.25v1.5h15.5v-1.5zM18.5 6v9H20V6h-1.5zm-.75-2.25h-7.5v1.5h7.5v-1.5zm-8.1-.3L8.3 1.65l-1.2.9 1.35 1.8 1.2-.9zm.6.3a.75.75 0 01-.6-.3l-1.2.9a2.25 2.25 0 001.8.9v-1.5zM20 6a2.25 2.25 0 00-2.25-2.25v1.5a.75.75 0 01.75.75H20zm-2.25 11.25A2.25 2.25 0 0020 15h-1.5a.75.75 0 01-.75.75v1.5zM0 15a2.25 2.25 0 002.25 2.25v-1.5A.75.75 0 011.5 15H0zM6.5 2.25a.75.75 0 01.6.3l1.2-.9a2.25 2.25 0 00-1.8-.9v1.5zM2.25.75A2.25 2.25 0 000 3h1.5a.75.75 0 01.75-.75V.75z"
                fill="currentColor"
            />
        </svg>
    );
}

export function GearIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={24} height={24} viewBox="0 0 24 24" fill="none" {...props}>
            <path
                d="M6.775 5.52a1.484 1.484 0 00-2.028.542L3.231 8.688c-.41.71-.166 1.617.543 2.027.99.571.99 1.999 0 2.57a1.484 1.484 0 00-.543 2.027l1.516 2.626c.41.71 1.318.953 2.028.543A1.484 1.484 0 019 19.766c0 .82.664 1.484 1.484 1.484h3.032c.82 0 1.484-.664 1.484-1.484a1.484 1.484 0 012.225-1.285c.71.41 1.617.167 2.027-.543l1.516-2.626c.41-.71.167-1.617-.543-2.027a1.484 1.484 0 010-2.57c.71-.41.953-1.317.543-2.027l-1.516-2.626a1.484 1.484 0 00-2.027-.543 1.483 1.483 0 01-2.225-1.285c0-.82-.664-1.484-1.484-1.484h-3.032c-.82 0-1.484.664-1.484 1.484a1.484 1.484 0 01-2.226 1.285z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
            <path
                d="M15.085 12a3.085 3.085 0 11-6.17 0 3.085 3.085 0 016.17 0z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function ClockIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={18} height={18} viewBox="0 0 20 20" fill="none" {...props}>
            <path
                d="M13.333 10H10V5.415m7.708 4.583a7.708 7.708 0 11-15.416 0 7.708 7.708 0 0115.416 0z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function MenuTwoIcon(props: IconProps) {
    return (
        <svg width={16} height={12} viewBox="0 0 16 12" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
            <path
                fillRule="evenodd"
                clipRule="evenodd"
                d="M0.583252 1C0.583252 0.585788 0.919038 0.25 1.33325 0.25H14.6666C15.0808 0.25 15.4166 0.585786 15.4166 1C15.4166 1.41421 15.0808 1.75 14.6666 1.75L1.33325 1.75C0.919038 1.75 0.583252 1.41422 0.583252 1ZM0.583252 11C0.583252 10.5858 0.919038 10.25 1.33325 10.25L14.6666 10.25C15.0808 10.25 15.4166 10.5858 15.4166 11C15.4166 11.4142 15.0808 11.75 14.6666 11.75L1.33325 11.75C0.919038 11.75 0.583252 11.4142 0.583252 11ZM1.33325 5.25C0.919038 5.25 0.583252 5.58579 0.583252 6C0.583252 6.41421 0.919038 6.75 1.33325 6.75L7.99992 6.75C8.41413 6.75 8.74992 6.41421 8.74992 6C8.74992 5.58579 8.41413 5.25 7.99992 5.25L1.33325 5.25Z"
                fill="currentColor"
            />
        </svg>
    );
}

export function XIcon(props: IconProps) {
    return (
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width={24}
            height={24}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            {...props}
        >
            <path d="M18 6L6 18M6 6l12 12" />
        </svg>
    );
}

export function CheckCircleIcon(props: IconProps) {
    return (
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width={24}
            height={24}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            {...props}
        >
            <circle cx={12} cy={12} r={10} />
            <path d="M16 9l-5.5 5.5L8 12" />
        </svg>
    );
}

export function ChevronDownIcon(props: IconProps) {
    return (
        <svg width={20} height={20} viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
            <path
                d="M4.792 7.396L10 12.604l5.208-5.208"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function LogOutIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={24} height={24} viewBox="0 0 24 24" fill="none" {...props}>
            <path
                d="M4 12h7.75M8 8l-3.998 4 3.997 4M9.75 4.996V4.25a1.5 1.5 0 011.5-1.5h6a1.5 1.5 0 011.5 1.5v15.5a1.5 1.5 0 01-1.5 1.5h-6a1.5 1.5 0 01-1.5-1.5V19"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export function SearchIcon(props: IconProps) {
    return (
        <svg xmlns="http://www.w3.org/2000/svg" width={20} height={20} viewBox="0 0 20 20" fill="none" {...props}>
            <path
                d="M14.382 14.383l3.325 3.326m-1.249-8.334a7.082 7.082 0 01-7.083 7.081 7.082 7.082 0 110-14.163 7.082 7.082 0 017.083 7.082z"
                stroke="currentColor"
                strokeWidth={1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}
