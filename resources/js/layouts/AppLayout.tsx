import { Dropdown, Header, Heading, Link, Main, Sidebar } from '@fluxui-dev/react';
import {
    ArchiveBoxXMarkIcon,
    ArrowRightStartOnRectangleIcon,
    Bars2Icon,
    BookOpenIcon,
    ClipboardDocumentListIcon,
    Cog6ToothIcon,
    ComputerDesktopIcon,
    GlobeAltIcon,
    UsersIcon,
} from '@fluxui-dev/react/icons';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export interface SharedProps {
    auth: { user: { name: string; isAdmin: boolean } | null };
    [key: string]: unknown;
}

/** Every signed-in page's frame: the sidebar, a header with the sidebar toggle on small screens, and the page. */
export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-white dark:bg-zinc-800">
            <Link
                href="#main-content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-white focus:px-4 focus:py-2 dark:focus:bg-zinc-900"
            >
                Skip to the page
            </Link>

            <Sidebar
                sticky
                collapsible
                className="border-r border-zinc-200 bg-zinc-50 print:hidden dark:border-zinc-700 dark:bg-zinc-900"
            >
                <Sidebar.Header>
                    <Sidebar.Brand
                        href="/"
                        name="Lab Software"
                        logo={<ComputerDesktopIcon variant="micro" />}
                        logoClassName="size-7 rounded-md bg-zinc-900 text-white dark:bg-white dark:text-zinc-900"
                    />
                    <Sidebar.Collapse className="in-data-flux-sidebar-on-desktop:not-in-data-flux-sidebar-collapsed-desktop:-mr-2" />
                </Sidebar.Header>

                <Sidebar.Nav>
                    <Sidebar.Item icon={BookOpenIcon} href="/">
                        Courses
                    </Sidebar.Item>
                    <Sidebar.Item icon={GlobeAltIcon} href="/college-wide">
                        College-wide
                    </Sidebar.Item>
                </Sidebar.Nav>

                <Sidebar.Spacer />

                {auth.user?.isAdmin && (
                    <Sidebar.Nav>
                        <Sidebar.Item icon={ArchiveBoxXMarkIcon} href="/removals">
                            Removals
                        </Sidebar.Item>
                        <Sidebar.Item icon={UsersIcon} href="/users">
                            Users
                        </Sidebar.Item>
                        <Sidebar.Item icon={ClipboardDocumentListIcon} href="/activity">
                            Activity log
                        </Sidebar.Item>
                        <Sidebar.Item icon={Cog6ToothIcon} href="/settings">
                            Settings
                        </Sidebar.Item>
                    </Sidebar.Nav>
                )}

                {auth.user && (
                    <Dropdown position="top" align="start">
                        <Dropdown.Trigger>
                            <Sidebar.Profile name={auth.user.name} />
                        </Dropdown.Trigger>
                        <Dropdown.Menu>
                            <div className="px-2 py-1.5">
                                <Heading>{auth.user.name}</Heading>
                            </div>
                            <Dropdown.Separator />
                            <Dropdown.Item icon={ArrowRightStartOnRectangleIcon} href="/logout" method="post">
                                Log out
                            </Dropdown.Item>
                        </Dropdown.Menu>
                    </Dropdown>
                )}
            </Sidebar>

            <Header className="print:hidden lg:hidden">
                <Sidebar.Toggle className="lg:hidden" icon={Bars2Icon} inset="left" aria-label="Open the menu" />
            </Header>

            <Main id="main-content" tabIndex={-1} className="pb-16 lg:pb-16">
                <div className="mx-auto max-w-5xl">{children}</div>
            </Main>
        </div>
    );
}

/** Shows a date from the server, like `2027-04-08`, as "8 April 2027". */
export function formatDate(date: string): string {
    return new Date(`${date}T00:00:00`).toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
    });
}
