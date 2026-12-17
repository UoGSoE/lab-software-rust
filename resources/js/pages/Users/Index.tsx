import {
    Badge,
    Button,
    Checkbox,
    Dropdown,
    Heading,
    Input,
    Pagination,
    Separator,
    Table,
    Text,
    type Paginator,
} from '@fluxui-dev/react';
import {
    EllipsisHorizontalIcon,
    EnvelopeIcon,
    MagnifyingGlassIcon,
    ShieldCheckIcon,
    ShieldExclamationIcon,
} from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import AppLayout from '@/layouts/AppLayout';

interface User {
    id: number;
    name: string;
    username: string;
    email: string;
    isAdmin: boolean;
    isYou: boolean;
    signedOff: string[];
}

interface Props {
    academicSession: string;
    users: Paginator & { data: User[] };
    filters: { search: string; admins: boolean; not_signed_off: boolean };
}

export default function Index({ academicSession, users, filters }: Props) {
    const [search, setSearch] = useState(filters.search);
    const [admins, setAdmins] = useState(filters.admins);
    const [notSignedOff, setNotSignedOff] = useState(filters.not_signed_off);
    const firstRender = useRef(true);

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timer = setTimeout(() => {
            const query: Record<string, string> = {};
            if (search.trim() !== '') query.search = search;
            if (admins) query.admins = 'true';
            if (notSignedOff) query.not_signed_off = 'true';

            router.get('/users', query, { preserveState: true, preserveScroll: true, replace: true });
        }, 300);

        return () => clearTimeout(timer);
    }, [search, admins, notSignedOff]);

    return (
        <AppLayout>
            <Head title="Users" />

            <Heading size="xl" level={1}>
                Users
            </Heading>
            <Text>Sign-offs are for {academicSession}.</Text>

            <Separator className="mt-6" />

            <div className="flex flex-col gap-4 pt-6 md:flex-row md:items-center">
                <Input
                    className="md:w-80"
                    icon={MagnifyingGlassIcon}
                    placeholder="Search by name, username or email"
                    aria-label="Search users"
                    value={search}
                    onValueChange={setSearch}
                    clearable
                />
                <Checkbox label="Only admins" checked={admins} onCheckedChange={setAdmins} />
                <Checkbox
                    label="Only people who haven't signed off"
                    checked={notSignedOff}
                    onCheckedChange={setNotSignedOff}
                />
            </div>

            {users.data.length === 0 ? (
                <Text className="mt-6">Nobody matches.</Text>
            ) : (
                <Table className="mt-6">
                    <Table.Columns>
                        <Table.Column>Name</Table.Column>
                        <Table.Column className="hidden md:table-cell">Email</Table.Column>
                        <Table.Column>Signed off</Table.Column>
                        <Table.Column className="w-0">
                            <span className="sr-only">Actions</span>
                        </Table.Column>
                    </Table.Columns>
                    <Table.Rows>
                        {users.data.map((user) => (
                            <Table.Row key={user.id}>
                                <Table.Cell>
                                    <div className="flex items-center gap-2">
                                        <span>{user.name.trim() || user.email}</span>
                                        {user.isAdmin && <Badge color="emerald">Admin</Badge>}
                                    </div>
                                    <Text size="sm">{user.username}</Text>
                                </Table.Cell>
                                <Table.Cell className="hidden md:table-cell">
                                    <a href={`mailto:${user.email}`} className="hover:underline">
                                        {user.email}
                                    </a>
                                </Table.Cell>
                                <Table.Cell className="whitespace-normal">
                                    <div className="flex flex-wrap gap-1">
                                        {user.signedOff.map((code) => (
                                            <Badge key={code} size="sm">
                                                {code}
                                            </Badge>
                                        ))}
                                    </div>
                                </Table.Cell>
                                <Table.Cell>
                                    <Dropdown align="end">
                                        <Dropdown.Trigger>
                                            <Button
                                                icon={EllipsisHorizontalIcon}
                                                size="sm"
                                                variant="ghost"
                                                inset="top bottom"
                                                tooltip={`Actions for ${user.name.trim() || user.email}`}
                                            />
                                        </Dropdown.Trigger>
                                        <Dropdown.Menu>
                                            <Dropdown.Item
                                                icon={EnvelopeIcon}
                                                onClick={() =>
                                                    window.open(`/users/${user.id}/emails/opening`, '_blank')
                                                }
                                            >
                                                Preview their opening email
                                            </Dropdown.Item>
                                            <Dropdown.Item
                                                icon={EnvelopeIcon}
                                                onClick={() => window.open('/emails/closing', '_blank')}
                                            >
                                                Preview the closing reminder
                                            </Dropdown.Item>
                                            {!user.isYou && (
                                                <>
                                                    <Dropdown.Separator />
                                                    <Dropdown.Item
                                                        icon={user.isAdmin ? ShieldExclamationIcon : ShieldCheckIcon}
                                                        href={`/users/${user.id}/admin`}
                                                        method="post"
                                                        preserveScroll
                                                    >
                                                        {user.isAdmin ? 'Remove admin rights' : 'Make admin'}
                                                    </Dropdown.Item>
                                                </>
                                            )}
                                        </Dropdown.Menu>
                                    </Dropdown>
                                </Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}

            <Pagination paginator={users} scrollTo className="mt-6" />
        </AppLayout>
    );
}
