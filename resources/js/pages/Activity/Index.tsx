import { Heading, Input, Pagination, Select, Separator, Table, Text, type Paginator } from '@fluxui-dev/react';
import { MagnifyingGlassIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import AppLayout from '@/layouts/AppLayout';

interface Log {
    id: number;
    who: string | null;
    message: string;
    created_at: string;
}

interface Props {
    logs: Paginator & { data: Log[] };
    people: { id: number; name: string }[];
    filters: { search: string; user: number | null };
}

export default function Index({ logs, people, filters }: Props) {
    const [search, setSearch] = useState(filters.search);
    const [user, setUser] = useState(filters.user?.toString() ?? '');
    const firstRender = useRef(true);

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timer = setTimeout(() => {
            const query = Object.fromEntries(
                Object.entries({ search, user }).filter(([, value]) => value.trim() !== ''),
            );

            router.get('/activity', query, { preserveState: true, preserveScroll: true, replace: true });
        }, 300);

        return () => clearTimeout(timer);
    }, [search, user]);

    return (
        <AppLayout>
            <Head title="Activity" />

            <Heading size="xl" level={1}>
                Activity
            </Heading>
            <Text>Who changed what, newest first.</Text>

            <Separator className="mt-6" />

            <div className="flex flex-col gap-2 pt-6 md:flex-row">
                <Input
                    label="Search"
                    icon={MagnifyingGlassIcon}
                    placeholder="Eg, Matlab"
                    value={search}
                    onValueChange={setSearch}
                    clearable
                />
                <Select label="Person" value={user} onValueChange={setUser}>
                    <Select.Option value="">Everyone</Select.Option>
                    {people.map((person) => (
                        <Select.Option key={person.id} value={person.id.toString()}>
                            {person.name}
                        </Select.Option>
                    ))}
                </Select>
            </div>

            {logs.data.length === 0 ? (
                <Text className="mt-6">Nothing has been recorded{search || user ? ' that matches' : ' yet'}.</Text>
            ) : (
                <Table className="mt-6">
                    <Table.Columns>
                        <Table.Column>When</Table.Column>
                        <Table.Column>Who</Table.Column>
                        <Table.Column className="w-1/2">What</Table.Column>
                    </Table.Columns>
                    <Table.Rows>
                        {logs.data.map((log) => (
                            <Table.Row key={log.id}>
                                <Table.Cell className="whitespace-nowrap">{formatWhen(log.created_at)}</Table.Cell>
                                <Table.Cell>{log.who ?? 'The system'}</Table.Cell>
                                <Table.Cell className="whitespace-normal">{log.message}</Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}

            <Pagination paginator={logs} scrollTo className="mt-6" />
        </AppLayout>
    );
}

function formatWhen(timestamp: string): string {
    return new Date(timestamp).toLocaleString('en-GB', { dateStyle: 'medium', timeStyle: 'short' });
}
